//! One queue for identifying release candidates, whoever asked for it.
//!
//! The queue is the rows of `import_candidate_standing` that say `queued`, and
//! is kept nowhere else. The write that asks for an identification, and the
//! write of whatever ends or replaces the wait, is a write of the candidate's
//! row, so what was written last is what happens.
//!
//! A candidate is admitted one of two ways:
//!
//! - **Automatic**, its calls at [`CallPriority::Background`]: a scan or a
//!   combine that finds a release for the first time while identification runs
//!   on its own admits it in the write that stores it. Nothing else admits a
//!   candidate on its own.
//! - **Requested**, its calls at [`CallPriority::Requested`] and ahead of
//!   automatic admissions: a person asked for it
//!   ([`IdentificationHandle::rerun_identify`]).
//!
//! A candidate a person has open in a pane ([`ShownCandidate`]) is started
//! ahead of every other that waits, and its runs' calls, those already waiting
//! included, are admitted at [`CallPriority::Awaited`] until the pane shows
//! another candidate.
//!
//! A run answers a folder before its pictures are read, so that a match shows
//! without waiting for them, and the stored answer is owed a check against
//! them. The checks are a queue of their own beside the runs: they take none of
//! the slots, nothing shows them, and their lookups are admitted after every
//! other, at [`CallPriority::Deferred`], but for the folder a person has open.
//! The check of a folder a person has open starts at once, and every other one
//! once the check before it has handed its pictures to the reader. Automatic
//! import waits for the check of its own folder.
//!
//! An identification ends when its answer is stored or fails, when its
//! candidate can no longer be answered, when a person's decision about the
//! candidate ends it, or when a person cancels it; nothing about a cancel is
//! kept. One run answers each candidate with the same files.
//!
//! One loop runs the queue for the library's lifetime: it takes the next row
//! for each free slot, follows the import bus's events in the order they were
//! sent, stops each run that its candidate's row names no more, and hands each
//! answer to a settle task, which reads the matched pressing and writes the
//! verdict. A settle holds no slot: the next candidate starts as soon as a run
//! answers. The queue is the only writer of verdicts. A result writes the draft only when it found one release, and a
//! run that stores an auto-importable verdict, however it was admitted, ends
//! the identification with that write.
//!
//! The loop then fetches the cover of each pick a verdict stores, of each
//! failed fetch a person retries, and, as the library opens, of each pick that
//! a closed library left to fetch, each as a task that no identification waits
//! on. The candidate's import is decided when its cover's fetch ends, or at the
//! verdict's write when the pick offers no cover: it starts when "Import
//! automatically when identified" is on, or when a person asked for it
//! meanwhile.

use super::folder_scanner::FolderCandidate;
use crate::extraction::ExtractionSource;
use crate::tables::{AnswerPictures, NewImportCandidateVerdict};
use crate::IdentifyRunId;
use crate::{Admission, CandidateFiles};
use crate::{ImportEvent, ImportServiceHandle, RunAnswer, RunReport, ScanEvent};
use bae_catalogs::rate_limiter::{CallClass, CallPriority, CallWork};
use bae_identify::LookupChoices;
use bae_identify::{IdentifyState, TerminalVerdict, TitleSearch};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::{debug, info, warn};

mod handle;
mod queue;
mod run_start;
mod settle;
mod shown;

pub use handle::IdentificationHandle;
use run_start::{candidate_run_start, CandidateRunStart};
use settle::*;
pub use shown::ShownCandidate;
use shown::ShownCandidates;

/// How many runs go at once: a cap on local work such as OCR, since the
/// provider rate limiter already paces the network. Settles run beside them.
pub const MAX_IN_FLIGHT: usize = 4;

/// The services the queue runs on.
#[derive(Clone)]
struct Context {
    import: ImportServiceHandle,
    /// Import's tables, which the queue reads candidates' stored state from.
    tables: crate::tables::ImportTables,
    /// The library's records, which name the sides of a catalog release the
    /// queue's answer cannot read.
    records: bae_records::Records,
    /// Where a bug in the queue's work is reported.
    diagnostics: bae_diagnostics::Diagnostics,
    /// The catalogs the runs ask, which the queue tells what work a person
    /// awaits.
    catalogs: crate::CatalogSessions,
    /// The candidates the open panes show, which each pane changes itself.
    shown: ShownCandidates,
}

/// What the handle asks the queue's loop for.
enum Command {
    /// A person's request put candidates on the queue.
    Asked,
    /// A pane shows another candidate, or none.
    Shown,
    /// Start again, as checks, the checks against pictures that are running.
    RestartChecks,
    /// A person cancelled the identification of `asked`, or of every candidate
    /// with none named, whose write ended `cancelled`. `done` hears once their
    /// runs have stopped.
    Cancelled {
        asked: Vec<crate::CandidateKey>,
        cancelled: Vec<crate::tables::CancelledIdentification>,
        done: tokio::sync::oneshot::Sender<()>,
    },
    /// Say when every identification `drain` names has ended.
    #[cfg(any(test, feature = "test-utils"))]
    AwaitDrained { drain: Drain, drained: tokio::sync::oneshot::Sender<()> },
    /// Say when every command sent before this one has been handled and the
    /// queue has started what it has room for.
    #[cfg(any(test, feature = "test-utils"))]
    AwaitCommandsTaken { taken: tokio::sync::oneshot::Sender<()> },
}

/// Which identifications a test waits to see end.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone, Copy)]
enum Drain {
    Automatic,
    Every,
}

/// Start the identification queue over `import`, reading import's tables
/// `tables` and the library's records `records`, telling `catalogs` what work a
/// person awaits, and reporting bugs to `diagnostics`. There is one per
/// import service, since it takes the service's event feed.
pub(crate) fn start(
    import: ImportServiceHandle,
    tables: crate::tables::ImportTables,
    records: bae_records::Records,
    diagnostics: bae_diagnostics::Diagnostics,
    catalogs: crate::CatalogSessions,
) -> IdentificationHandle {
    let token = CancellationToken::new();
    let tasks = TaskTracker::new();
    let shown = ShownCandidates::new();
    let context = Context { import, tables, records, diagnostics, catalogs, shown };

    let mut bus =
        context.import.take_event_feed().expect("one identification queue per import service");
    let (command_tx, mut command_rx) = mpsc::unbounded_channel();
    let (retried_cover_tx, mut retried_cover_rx) = mpsc::unbounded_channel();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("identification queue runtime");
    let runtime_handle = runtime.handle().clone();
    let loop_token = token.clone();
    let loop_context = context.clone();
    let loop_tasks = tasks.clone();
    #[expect(
        clippy::disallowed_methods,
        reason = "the queue runs under caught, and the executor thread waits for the tracker before it ends"
    )]
    tasks.spawn_on(
        async move {
            let ran = bae_util::task_failure::caught(
                "run the identification queue",
                queue::run(
                    &loop_context,
                    &loop_token,
                    &mut bus,
                    &mut command_rx,
                    &mut retried_cover_rx,
                ),
            )
            .await;
            // A queue that panicked is reported and stopped as a shutdown
            // stops it, so its executor ends and what asks it after hears it
            // has stopped.
            if let Err(bug) = ran {
                loop_context.diagnostics.panicked(bug);
                loop_token.cancel();
                loop_tasks.close();
            }
        },
        &runtime_handle,
    );

    let completion_tasks = tasks.clone();
    let (ended_token, ended_tasks) = (token.clone(), tasks.clone());
    let executor_thread = context
        .diagnostics
        .spawn_thread_reported(
            "bae-import-identification",
            move || runtime.block_on(completion_tasks.wait()),
            // An executor that panicked is reported and stopped as a shutdown
            // stops it, so what asks the queue after hears it has stopped.
            move |_| {
                ended_token.cancel();
                ended_tasks.close();
            },
        )
        .expect("identification queue executor thread");

    IdentificationHandle::new(
        token,
        tasks,
        executor_thread,
        command_tx,
        retried_cover_tx,
        context.shown.clone(),
        context.import.clone(),
    )
}

#[cfg(test)]
#[path = "identification_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "identification/automatic_run_tests.rs"]
mod automatic_run_tests;

#[cfg(test)]
#[path = "identification/musicbrainz_wait_tests.rs"]
mod musicbrainz_wait_tests;
