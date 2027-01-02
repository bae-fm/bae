//! What each event does to what the loop keeps in memory. What an event says
//! happened to a candidate is in the candidate's row already, written before the
//! event was sent: the loop reads the rows again and follows them.

use super::*;
use crate::stored_end::store_end;
use crate::ImportProgress;

/// Apply `events` in the order they were sent.
pub(super) async fn handle_events(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
    checking: &mut JoinSet<(IdentifyRunId, checks::CheckEnd)>,
    events: Vec<ImportEvent>,
) {
    let mut rows_changed = false;
    for event in events {
        if let ImportEvent::IdentifyStateChanged { candidate_key, run, report } = event {
            if queue.is_going(run) {
                advance(context, queue, settle_token, settling, run, report).await;
            } else {
                checks::advance(
                    context,
                    queue,
                    settle_token,
                    checking,
                    &candidate_key,
                    run,
                    report,
                );
            }
        } else {
            rows_changed |= changes_rows(queue, event);
        }
    }
    if rows_changed {
        follow_rows(context, queue).await;
    }
}

/// Whether `event` tells of a change that may have moved a candidate's
/// identification or its check.
fn changes_rows(queue: &mut Queue, event: ImportEvent) -> bool {
    match event {
        ImportEvent::Scan(
            ScanEvent::FolderCandidate { .. }
            | ScanEvent::CandidateDiscovered { .. }
            | ScanEvent::CandidateBindingChanged { .. }
            | ScanEvent::InvalidCandidate(_)
            | ScanEvent::CandidateMetadataChanged { .. }
            | ScanEvent::CandidateSkipChanged { .. }
            | ScanEvent::CandidateRemoved { .. },
        )
        | ImportEvent::ImportAwaitsPickCover { .. } => true,
        // Taken by an import, which says so once, in its first report: its
        // `Preparing`, sent before it writes anything.
        ImportEvent::ImportProgress { progress: ImportProgress::Preparing { .. }, .. } => true,
        // The write of a scan's end has each check that could not reach its
        // folder wait again. A scan that finds a folder as it was announces
        // nothing else.
        ImportEvent::Scan(ScanEvent::Finished) => {
            queue.checks.follow_rows();
            false
        }
        ImportEvent::Scan(ScanEvent::WatchedFoldersChanged { .. })
        | ImportEvent::ImportProgress { .. }
        | ImportEvent::IdentifyStateChanged { .. }
        | ImportEvent::SignalsUpdated { .. } => false,
    }
}

/// One report of `run`, which is going.
async fn advance(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
    run: IdentifyRunId,
    report: RunReport,
) {
    let index = queue.index_of(run).expect("the caller found the run going");
    let answer = match report {
        // The run ended with no answer, as when its folder is out of reach,
        // which ends the identification of its candidate alone.
        RunReport::Unanswered(IdentifyState::Idle) => {
            end_unanswered(context, queue, settle_token, settling, index, Unanswered::Ended);
            return;
        }
        RunReport::Unanswered(_) => return,
        RunReport::Answered(answer) => answer,
    };
    let held = &mut queue.runs[index];
    let candidate = held.candidate.clone();
    let answered = AnsweredRun { key: candidate.key(), files: held.files.clone(), run };
    // The run ended on its own; only its extraction may still be working.
    context.import.cancel_candidate_extraction(&answered.key);
    let settle_token = settle_token.child_token();
    held.state = RunState::Settling { abandon: settle_token.clone() };
    queue.look_for_waiting = true;
    let context = context.clone();
    #[expect(
        clippy::disallowed_methods,
        reason = "the settle catches its own panic, and the queue joins every settle in its set and tells of a failed join"
    )]
    settling.spawn(async move {
        let settle = settle_answer(&context, &candidate, run, answer, &settle_token);
        let settled = settled_or_failed(&context, &answered, &settle_token, settle).await;
        (answered, settled)
    });
}

/// How a run of the queue's ends that has no answer.
pub(super) enum Unanswered {
    /// It ended and said nothing.
    Ended,
    /// It could not start.
    NotStarted(crate::SaveFailure),
}

/// Store how the run at `index`, which has no answer, ended, beside the queue's
/// runs and holding no slot. The run stays with the queue until its row says so.
pub(super) fn end_unanswered(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
    index: usize,
    unanswered: Unanswered,
) {
    let held = &mut queue.runs[index];
    let ended = AnsweredRun { key: held.candidate.key(), files: held.files.clone(), run: held.run };
    let closing = settle_token.child_token();
    held.state = RunState::Settling { abandon: closing.clone() };
    queue.look_for_waiting = true;
    let context = context.clone();
    #[expect(
        clippy::disallowed_methods,
        reason = "the write catches its own panic, and the queue joins every settle in its set and tells of a failed join"
    )]
    settling.spawn(async move {
        let AnsweredRun { key, files: _, run } = &ended;
        let (import, diagnostics) = (&context.import, &context.diagnostics);
        let end = async {
            match unanswered {
                Unanswered::Ended => {
                    let what = "End the identification of a run that did not answer";
                    let write = || import.end_identification_run(key, *run);
                    store_end(diagnostics, what, key, &closing, write).await;
                }
                Unanswered::NotStarted(failure) => {
                    let what = "Record that an identification run could not start";
                    let write = || import.fail_identification_start(key, *run, failure.clone());
                    store_end(diagnostics, what, key, &closing, write).await;
                }
            }
            Settled::RunEnded
        };
        let settled = settled_or_failed(&context, &ended, &closing, end).await;
        (ended, settled)
    });
}

#[cfg(test)]
#[path = "reactions_tests.rs"]
mod tests;
