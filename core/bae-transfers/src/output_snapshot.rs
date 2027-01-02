//! The export and save queue's types. The queue is the `output_queue` table:
//! the Storage Manager's inspector and the automation surface's export status
//! read it while a release is copied or saved out to a folder, and the
//! percent the active one has reached travels apart, keyed by release.
//!
//! An entry names its release by id only. What the pane shows of the release,
//! its title, is read with the queue, so an edit to the release shows on its
//! row while it waits.

use crate::release_queue::{QueuedRelease, ReleaseQueueProgress};
use bae_diagnostics::UiError;
#[cfg(desktop)]
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Where an entry stands. `Progress` is how far an active one has got:
/// `()` where a reader takes progress apart from the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputStep<Progress> {
    Queued,
    Active { progress: Progress },
    Failed { error: UiError },
}

pub type OutputState = OutputStep<u8>;
/// An export's phase without its percent, which travels as its transfer.
pub type OutputPhase = OutputStep<()>;

/// A release to queue for export or save.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputEntry {
    pub release_id: String,
    /// When it was queued, in milliseconds since the epoch.
    pub created_at: i64,
    pub request: OutputRequest,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputOp<Progress> {
    pub release_id: String,
    pub created_at: i64,
    /// How many files the release had when the person queued it.
    pub file_count: u64,
    /// The files' total size in bytes when the person queued the release. The
    /// queue keeps both, so a row still shows the file count and size after
    /// the library removes the release.
    pub total_size: u64,
    pub request: OutputRequest,
    pub state: OutputStep<Progress>,
}

/// One queue entry as the pane shows it: the entry, and its release as the
/// library holds it now: `None` once the library no longer has it, since the
/// entry is still in the queue to cancel.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputRow<Progress> {
    pub op: OutputOp<Progress>,
    pub release: Option<QueuedRelease>,
}

pub type OutputPhaseRow = OutputRow<()>;

/// The queue as the pane shows it: every entry with its release, the
/// per-state counts, and whether the queue is paused.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputQueue<Progress> {
    pub rows: Vec<OutputRow<Progress>>,
    pub total: ReleaseQueueProgress,
    pub paused: bool,
}

pub type OutputSnapshot = OutputQueue<u8>;
/// The export queue as a reader that takes each export's percent apart sees
/// it: it changes only as entries come, go, start or fail, the queue pauses,
/// or a release it names changes.
#[cfg(desktop)]
pub type OutputPhaseSnapshot = OutputQueue<()>;

#[cfg(desktop)]
impl OutputPhaseSnapshot {
    /// The same rows with the active one's percent from `percents`, which
    /// holds an entry for every release the queue read as active. `None` when
    /// it lacks one.
    pub(crate) fn with_percents(self, percents: &BTreeMap<String, u8>) -> Option<OutputSnapshot> {
        let rows = self
            .rows
            .into_iter()
            .map(|OutputRow { op, release }| {
                let state = match op.state {
                    OutputStep::Queued => OutputStep::Queued,
                    OutputStep::Active { progress: () } => {
                        OutputStep::Active { progress: *percents.get(&op.release_id)? }
                    }
                    OutputStep::Failed { error } => OutputStep::Failed { error },
                };
                Some(OutputRow {
                    op: OutputOp {
                        release_id: op.release_id,
                        created_at: op.created_at,
                        file_count: op.file_count,
                        total_size: op.total_size,
                        request: op.request,
                        state,
                    },
                    release,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(OutputSnapshot { rows, total: self.total, paused: self.paused })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputRequest {
    pub target_dir: PathBuf,
    pub kind: OutputKind,
}

/// What a queued release-level output produces at its target dir. `Export`
/// reconstructs the imported file set verbatim; `Save` renders the release
/// through the captured preset, naming each file by the captured filename
/// pattern and the folder by the captured folder pattern, and writing the cover
/// and loudness tags the captured extras ask for. Each is captured whole at
/// enqueue time, so a config edit or delete after enqueue can't change or
/// break a queued save: the worker never re-reads config.
#[derive(Debug, Clone, PartialEq)]
pub enum OutputKind {
    Export,
    Save {
        preset: bae_preferences::SavePreset,
        filename_pattern: bae_preferences::SaveFilenamePattern,
        folder_pattern: bae_preferences::SaveFolderPattern,
        extras: bae_preferences::SaveExtras,
    },
}

#[cfg(all(test, desktop))]
#[path = "output_snapshot_tests.rs"]
mod tests;
