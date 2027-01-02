//! The loop that runs the identification queue. The queue itself is the rows
//! of `import_candidate_standing` that say `queued`: whoever asks for an
//! identification, and whatever ends one, writes the candidate's row in the
//! write that does so, and the loop takes the next row. In memory the loop keeps
//! what the rows do not say: the tasks of the runs it has going, and the checks
//! it has started. Which candidate each open pane shows is in memory too, and the
//! panes change it ([`ShownCandidates`]). Surfaces read the rows.

use super::*;
use crate::tables::NextIdentification;
use bae_catalogs::providers::Awaiting;
use futures_util::StreamExt as _;
use std::collections::BTreeSet;
use tokio::task::JoinSet;

mod checks;
mod finish;
mod reactions;

use crate::stored_end::WRITE_AGAIN_AFTER;
use bae_util::task_failure::TaskFailed;
use finish::finish;
use reactions::{end_unanswered, handle_events, Unanswered};

/// A run that the loop started for the candidate it took off the queue.
struct Run {
    candidate: FolderCandidate,
    files: CandidateFiles,
    /// What a test waits for the runs of.
    #[cfg(any(test, feature = "test-utils"))]
    admission: Admission,
    run: IdentifyRunId,
    /// What the catalogs know its calls by, so a person opening the candidate,
    /// or one that waits for its answer, moves them ahead.
    work: CallWork,
    state: RunState,
}

enum RunState {
    /// It asks the catalogs, holding one of the queue's slots.
    Going,
    /// It answered, and its answer is settled, or it ended with no answer, and
    /// its end is stored. It holds no slot: reading the release the answer picks
    /// runs beside the queue rather than ahead of the next run.
    Settling {
        /// Tells the settle to give its answer up before it writes, and the end
        /// not to be written again.
        abandon: CancellationToken,
    },
}

/// What the loop keeps in memory.
#[derive(Default)]
pub(super) struct Queue {
    /// In the order they started.
    runs: Vec<Run>,
    /// The files the shown candidates were being identified as when the loop
    /// last read the rows: a shown candidate may wait for the run of another
    /// with the same files.
    shown_files: Vec<CandidateFiles>,
    /// The work whose calls the catalogs admit as awaited.
    awaited: BTreeSet<CallWork>,
    /// Whether the loop is to look for a row to take once it has a free slot:
    /// from a change that may have left one waiting until it finds none.
    look_for_waiting: bool,
    /// Whether the store failed the last take, so the loop takes again after
    /// [`WRITE_AGAIN_AFTER`] if nothing wakes it sooner.
    take_failed: bool,
    /// The fetches of picks' covers that the loop runs, by id.
    covers: std::collections::HashSet<String>,
    /// Whether the loop is to look for the covers that the rows say are to
    /// fetch: from a change that may have left one until it has read them.
    look_for_covers: bool,
    /// [`Self::take_failed`] for the last read of the covers to fetch.
    cover_read_failed: bool,
    /// The checks of stored answers against their folders' pictures, which
    /// take no slot.
    checks: checks::Checks,
}

impl Queue {
    /// Tell the catalogs the work of every run and every check a person has
    /// open, where it changed.
    fn await_shown_work(&mut self, context: &Context) {
        let open = context.shown.now();
        let shown = |run: &&Run| {
            open.contains(&run.candidate.key()) || self.shown_files.contains(&run.files)
        };
        let awaited = self
            .runs
            .iter()
            .filter(shown)
            .map(|run| run.work)
            .chain(self.checks.awaited_work(&open))
            .collect();
        if awaited != self.awaited {
            context.catalogs.await_work(Awaiting::Identification, &awaited);
            self.awaited = awaited;
        }
    }

    fn index_of(&self, run: IdentifyRunId) -> Option<usize> {
        self.runs.iter().position(|held| held.run == run)
    }

    /// Whether `run` is going: it has not answered, and the loop has not
    /// dropped it.
    fn is_going(&self, run: IdentifyRunId) -> bool {
        self.runs.iter().any(|held| held.run == run && matches!(held.state, RunState::Going))
    }

    fn has_a_free_slot(&self) -> bool {
        self.runs.iter().filter(|run| matches!(run.state, RunState::Going)).count() < MAX_IN_FLIGHT
    }

    /// Whether no run and no waiting row that `drain` names is left.
    #[cfg(any(test, feature = "test-utils"))]
    async fn is_drained(&self, context: &Context, drain: super::Drain) -> bool {
        let named = |admission: Admission| match drain {
            super::Drain::Automatic => admission == Admission::Automatic,
            super::Drain::Every => true,
        };
        let waiting = context.tables.queue_for_test().await.expect("a test reads the queue");
        !self.runs.iter().any(|run| named(run.admission))
            && !waiting.into_iter().any(|(_, admission)| named(admission))
    }

    /// Stop every run the queue has going, at shutdown.
    async fn stop_every_run(&self, context: &Context) {
        for run in &self.runs {
            if matches!(run.state, RunState::Going) {
                context.import.stop_run(&run.candidate.key(), run.run);
            }
        }
        checks::stop_all(context, self).await;
    }
}

/// Bring what the loop keeps in memory in line with the rows, after something
/// other than the loop may have changed them. A run that its candidate's row
/// names no more stops. An answer being settled whose candidate is identified
/// again settles to its end, as its write may have begun; where a decision
/// refused the answer it is given up, and otherwise it settles to its end.
async fn follow_rows(context: &Context, queue: &mut Queue) {
    queue.look_for_waiting = true;
    queue.checks.follow_rows();
    let running: Vec<_> = queue.runs.iter().map(|run| run.candidate.key()).collect();
    let shown = context.shown.now();
    let keys = running.iter().chain(&shown);
    let in_flight = match context.tables.identifications_in_flight(keys).await {
        Ok(in_flight) => in_flight,
        Err(error) => {
            record(context, "Read what the queue's runs stand at", None, Err(error.into()));
            return;
        }
    };
    queue.shown_files = in_flight
        .iter()
        .filter(|held| shown.contains(&held.key))
        .map(|held| held.files.clone())
        .collect();
    for run in std::mem::take(&mut queue.runs) {
        let key = run.candidate.key();
        let now = in_flight.iter().find(|held| held.key == key);
        let over = now.and_then(|now| now.run) != Some(run.run)
            && match &run.state {
                RunState::Going => {
                    context.import.stop_run(&key, run.run);
                    true
                }
                RunState::Settling { .. } if now.is_some() => true,
                RunState::Settling { abandon } => {
                    let refused = is_refused(context, &key, run.run).await;
                    if refused {
                        abandon.cancel();
                    }
                    refused
                }
            };
        if !over {
            queue.runs.push(run);
        }
    }
}

/// Whether the answer of `run` is refused. One that cannot be read counts as
/// not refused: its write checks.
async fn is_refused(context: &Context, key: &crate::CandidateKey, run: IdentifyRunId) -> bool {
    match context.import.identification_answer_refused(run).await {
        Ok(refused) => refused,
        Err(error) => {
            record(
                context,
                "Read whether an identification run's answer is refused",
                Some(key),
                Err(error),
            );
            false
        }
    }
}

/// A person cancelled the identification of each of `asked`, whose write ended
/// `cancelled`: their runs stop, and an answer being settled is given up. A run
/// the loop did not start, such as a library release's re-identify sheet, stops
/// too. The check that an earlier answer is owed goes on.
async fn end_cancelled(
    context: &Context,
    queue: &mut Queue,
    asked: &[crate::CandidateKey],
    cancelled: &[crate::tables::CancelledIdentification],
) {
    queue.look_for_waiting = true;
    queue.checks.follow_rows();
    for run in cancelled.iter().filter_map(|cancelled| cancelled.run) {
        let Some(index) = queue.index_of(run) else {
            continue;
        };
        let run = queue.runs.remove(index);
        match run.state {
            RunState::Going => context.import.stop_run(&run.candidate.key(), run.run),
            RunState::Settling { abandon } => abandon.cancel(),
        }
    }
    for key in asked {
        // A check runs under the candidate's key and is no identification.
        let held = queue.runs.iter().any(|run| run.candidate.key() == *key);
        if !held && !queue.checks.is_running(key) {
            context.import.stop_identification(key);
        }
    }
    info!("identification: cancelled {} candidate(s)", cancelled.len());
}

/// What became of a standing write the queue made. The queue runs on its
/// own, so no caller waits on it to hear a failure: one is a bug, reported as
/// one, and the candidate reads as the table last held it.
pub(super) fn record(
    context: &Context,
    operation: &'static str,
    candidate: Option<&crate::CandidateKey>,
    written: Result<(), crate::ImportError>,
) {
    if let Err(error) = written {
        let cause = bae_util::error_text::CauseChain(&error);
        match candidate {
            Some(key) => context.diagnostics.report_failure_as(
                operation,
                &error,
                &format_args!("{key}: {cause}"),
            ),
            None => context.diagnostics.report_failure(operation, &error),
        }
    }
}

/// Run the queue until the token is cancelled.
pub(super) async fn run(
    context: &Context,
    token: &CancellationToken,
    bus: &mut crate::ImportEvents,
    commands: &mut mpsc::UnboundedReceiver<Command>,
) {
    let mut queue = Queue {
        look_for_waiting: true,
        look_for_covers: true,
        checks: checks::Checks::of_an_opened_library(),
        ..Queue::default()
    };
    // Nothing is awaited as the queue starts, whatever a queue before it left
    // awaited.
    context.catalogs.await_work(Awaiting::Identification, &queue.awaited);
    #[cfg(any(test, feature = "test-utils"))]
    let mut waiting_for_drain: Vec<(super::Drain, tokio::sync::oneshot::Sender<()>)> = Vec::new();
    #[cfg(any(test, feature = "test-utils"))]
    let mut commands_taken: Vec<tokio::sync::oneshot::Sender<()>> = Vec::new();
    let mut settling = JoinSet::<(AnsweredRun, Settled)>::new();
    let mut checking = JoinSet::<(IdentifyRunId, checks::CheckEnd)>::new();
    let mut fetching = JoinSet::<String>::new();
    // Shutdown cancels the settles and the covers' downloads and waits for
    // them rather than aborting a durable write.
    let settle_token = token.child_token();
    let fetch_token = token.child_token();

    loop {
        queue.await_shown_work(context);
        fill_slots(context, &mut queue, &settle_token, &mut settling).await;
        checks::fill(context, &mut queue, &settle_token, &mut checking).await;
        fetch_covers(context, &mut queue, &fetch_token, &mut fetching).await;
        #[cfg(any(test, feature = "test-utils"))]
        {
            for taken in std::mem::take(&mut commands_taken) {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "a test that stopped waiting needs no answer"
                )]
                let _ = taken.send(());
            }
            let idle = queue.checks.is_idle(context.import.picture_reader_awaited())
                && settling.is_empty()
                && checking.is_empty()
                && fetching.is_empty()
                && !queue.look_for_covers;
            for (drain, drained) in std::mem::take(&mut waiting_for_drain) {
                if !idle || !queue.is_drained(context, drain).await {
                    waiting_for_drain.push((drain, drained));
                    continue;
                }
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "a test that stopped waiting needs no answer"
                )]
                let _ = drained.send(());
            }
        }

        tokio::select! {
            biased;
            _ = token.cancelled() => {
                info!("identification: the queue is shutting down");
                queue.stop_every_run(context).await;
                while let Some(result) = settling.join_next().await {
                    if let Err(error) = result {
                        context.diagnostics.bug(TaskFailed::of_join(SETTLE_ANSWER, error));
                    }
                }
                while let Some(result) = checking.join_next().await {
                    if let Err(error) = result {
                        context.diagnostics.bug(TaskFailed::of_join(SETTLE_CHECK, error));
                    }
                }
                while let Some(result) = fetching.join_next().await {
                    if let Err(error) = result {
                        context.diagnostics.bug(TaskFailed::of_join(FETCH_COVER, error));
                    }
                }
                return;
            }
            Some(command) = commands.recv() => {
                // Every event sent before the command is on the bus by now, and
                // is heard first, so the command finds what they did done.
                let events = pending(bus).collect();
                handle_events(
                    context,
                    &mut queue,
                    &settle_token,
                    &mut settling,
                    &mut checking,
                    events,
                )
                .await;
                match command {
                    Command::Asked | Command::Shown => follow_rows(context, &mut queue).await,
                    Command::RestartChecks => checks::restart(context, &mut queue).await,
                    Command::CoverToFetch => queue.look_for_covers = true,
                    Command::Cancelled { asked, cancelled, done } => {
                        end_cancelled(context, &mut queue, &asked, &cancelled).await;
                        if done.send(()).is_err() {
                            debug!("identification: the cancel's caller left before it ended");
                        }
                    }
                    #[cfg(any(test, feature = "test-utils"))]
                    Command::AwaitDrained { drain, drained } => {
                        waiting_for_drain.push((drain, drained));
                    }
                    #[cfg(any(test, feature = "test-utils"))]
                    Command::AwaitCommandsTaken { taken } => {
                        // Answered after the next fill, once the command's
                        // candidates have the slots they can have.
                        commands_taken.push(taken);
                    }
                }
            }
            // A settle catches its own panic, so only its runtime ending can
            // fail its join.
            Some(result) = settling.join_next() => match result {
                Ok((answered, settled)) => {
                    finish(context, &mut queue, answered, settled).await;
                }
                Err(error) => {
                    context.diagnostics.bug(TaskFailed::of_join(SETTLE_ANSWER, error));
                }
            },
            Some(result) = checking.join_next() => match result {
                Ok((run, end)) => {
                    checks::finish(context, &mut queue, run, end).await;
                }
                Err(error) => {
                    context.diagnostics.bug(TaskFailed::of_join(SETTLE_CHECK, error));
                }
            },
            // A check's pictures are with the reader: the next one may start,
            // as the loop fills the queue again.
            Some(()) = queue.checks.next_handed_out() => {}
            // A fetch catches the panics of its download and of its write, so
            // its join fails when its runtime ends.
            Some(result) = fetching.join_next() => match result {
                Ok(fetch_id) => {
                    queue.covers.remove(&fetch_id);
                }
                Err(error) => {
                    context.diagnostics.bug(TaskFailed::of_join(FETCH_COVER, error));
                }
            },
            event = bus.recv() => {
                let Some(event) = event else {
                    info!("identification: the import event stream closed");
                    return;
                };
                let events = std::iter::once(event).chain(pending(bus)).collect();
                handle_events(
                    context,
                    &mut queue,
                    &settle_token,
                    &mut settling,
                    &mut checking,
                    events,
                )
                .await;
            }
            // The store failed the last take, or the last read of the covers to
            // fetch or of the checks: the loop makes it again.
            () = tokio::time::sleep(WRITE_AGAIN_AFTER),
                if queue.take_failed
                    || queue.cover_read_failed
                    || queue.checks.read_failed() => {}
        }
    }
}

/// The fetch of a pick's cover, as a failed join of its task names it.
const FETCH_COVER: &str = "store the cover of an identification's pick";

/// Reading which covers are to fetch, as a failure of it is named.
const READ_COVERS: &str = "Read the covers of picks left to fetch";

/// Fetch each cover that its row says is to fetch and that the queue does not
/// fetch yet, beside the queue's runs, holding no slot. A cover whose row can't
/// be read is reported and its fetch ended, so that its candidate offers Import
/// again with the cover its draft has.
async fn fetch_covers(
    context: &Context,
    queue: &mut Queue,
    token: &CancellationToken,
    fetching: &mut JoinSet<String>,
) {
    if !queue.look_for_covers {
        return;
    }
    let read = context.tables.pick_covers_to_fetch().await;
    let failed_before = std::mem::replace(&mut queue.cover_read_failed, read.is_err());
    let crate::tables::CoversToFetch { fetches, damaged } = match read {
        Ok(left) => left,
        // A failure after another is the same one still.
        Err(error) => {
            if !failed_before {
                record(context, READ_COVERS, None, Err(error.into()));
            }
            return;
        }
    };
    queue.look_for_covers = false;
    for cover in damaged {
        let crate::tables::DamagedPickCover { content_hash, fetch_id, candidate_key, error } =
            cover;
        if !queue.covers.insert(fetch_id.clone()) {
            continue;
        }
        record(context, READ_COVERS, Some(&candidate_key), Err(error.into()));
        let (import, token) = (context.import.clone(), token.clone());
        #[expect(
            clippy::disallowed_methods,
            reason = "the queue joins every fetch in its set and tells of a failed join"
        )]
        fetching.spawn(async move {
            import.end_damaged_pick_cover(&content_hash, &fetch_id, &candidate_key, &token).await;
            fetch_id
        });
    }
    for fetch in fetches {
        let fetch_id = fetch.pick.fetch_id.clone();
        if !queue.covers.insert(fetch_id.clone()) {
            continue;
        }
        let (import, token) = (context.import.clone(), token.clone());
        #[expect(
            clippy::disallowed_methods,
            reason = "the fetch catches the panics of its download and of its write, and the queue joins every fetch in its set and tells of a failed join"
        )]
        fetching.spawn(async move {
            import.fetch_pick_cover(fetch, &token).await;
            fetch_id
        });
    }
}

/// The events on the bus not yet taken off it.
fn pending(bus: &mut crate::ImportEvents) -> impl Iterator<Item = ImportEvent> + '_ {
    std::iter::from_fn(|| bus.try_recv().ok())
}

/// Taking the next candidate off the queue, as a failure of it is named.
const TAKE_NEXT: &str = "Take the next candidate to identify";

/// Start what the queue has room for.
async fn fill_slots(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
) {
    while queue.look_for_waiting && queue.has_a_free_slot() {
        let run = context.import.new_identification_run();
        let next = context.import.take_next_identification(run, context.shown.now()).await;
        let failed_before = std::mem::replace(&mut queue.take_failed, next.is_err());
        match next {
            Ok(Some(NextIdentification::Taken(taken))) => {
                start(context, queue, settle_token, settling, run, taken).await;
            }
            Ok(Some(NextIdentification::Damaged { key, error })) => {
                record(context, TAKE_NEXT, Some(&key), Err(error.into()));
            }
            Ok(None) => queue.look_for_waiting = false,
            // The rows still wait, for the loop's next take. A failure after
            // another is the same one still, which is reported already.
            Err(error) => {
                if !failed_before {
                    record(context, TAKE_NEXT, None, Err(error));
                }
                return;
            }
        }
    }
}

/// Start `run` of the candidate the queue took for it. Where it cannot start,
/// the failure is stored as the identification of the candidate and of each
/// copy, so its pane shows it and Retry identifies it again.
async fn start(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
    run: IdentifyRunId,
    taken: crate::tables::TakenIdentification,
) {
    let crate::tables::TakenIdentification { candidate, files, admission } = taken;
    let key = candidate.key();
    // A request made since the loop last read the rows put the candidate on the
    // queue over the run it had: that run stops here, and its settle goes on.
    if let Some(index) = queue.runs.iter().position(|run| run.candidate.key() == key) {
        let before = queue.runs.remove(index);
        if matches!(before.state, RunState::Going) {
            context.import.stop_run(&key, before.run);
        }
    }
    checks::give_way(context, queue, &files).await;
    let work = context.catalogs.new_work();
    let priority = match admission {
        Admission::Requested => CallPriority::Requested,
        Admission::Automatic => CallPriority::Background,
    };
    let class = CallClass::of_work(priority, work);
    info!("identification: identifying {key} as {class:?}");
    queue.runs.push(Run {
        candidate: candidate.clone(),
        files,
        #[cfg(any(test, feature = "test-utils"))]
        admission,
        run,
        work,
        state: RunState::Going,
    });
    queue.await_shown_work(context);
    let Err(error) = start_run(context, candidate, run, class).await else {
        return;
    };
    error!("identification: no run of {key} could start: {error}");
    let index = queue.runs.len() - 1;
    let not_started = Unanswered::NotStarted(crate::SaveFailure::NotWritten { error });
    end_unanswered(context, queue, settle_token, settling, index, not_started);
}

/// Start the driver of `run`, or say why it could not start.
async fn start_run(
    context: &Context,
    candidate: FolderCandidate,
    run: IdentifyRunId,
    class: CallClass,
) -> Result<(), String> {
    let key = candidate.key();
    let CandidateRunStart { choices, title_search } = candidate_run_start(context, &candidate)
        .await
        .map_err(|error| format!("could not read what {key} runs from: {error}"))?;
    let started = context
        .import
        .start_identification(
            run,
            key.clone(),
            ExtractionSource::Candidate { candidate },
            class,
            choices,
            title_search,
        )
        .await
        .map_err(|error| format!("could not read the sources to ask about {key}: {error}"))?;
    // bae refuses to switch every source off, so this is a library that no
    // longer keeps the rule.
    if !started {
        let error =
            crate::ImportError::Internal { detail: "no catalog is switched on to ask".to_string() };
        return Err(format!("could not find a source to ask about {key}: {error}"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "admission_tests.rs"]
mod admission_tests;

#[cfg(test)]
#[path = "queue/requests_tests.rs"]
mod requests_tests;

#[cfg(test)]
#[path = "queue/answer_tests.rs"]
mod answer_tests;

#[cfg(test)]
#[path = "queue_cancel_tests.rs"]
mod cancel_tests;

#[cfg(test)]
#[path = "queue/slot_tests.rs"]
mod slot_tests;

#[cfg(test)]
#[path = "queue/regrouping_tests.rs"]
mod regrouping_tests;
