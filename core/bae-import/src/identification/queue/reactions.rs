//! What each event does to what the loop keeps in memory. What an event says
//! happened to a candidate is in the candidate's row already, written before the
//! event was sent: the loop reads the rows again and follows them.

use super::*;
use crate::ImportProgress;

/// Apply `events` in the order they were sent.
pub(super) async fn handle_events(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
    checking: &mut JoinSet<(IdentifyRunId, CheckSettled)>,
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
            rows_changed |= follow_candidate(context, queue, event).await;
        }
    }
    if rows_changed {
        follow_rows(context, queue).await;
    }
}

/// Bring the check of each candidate `event` is about up to date. Returns
/// whether the event tells of a change that may have moved a candidate's
/// identification.
async fn follow_candidate(context: &Context, queue: &mut Queue, event: ImportEvent) -> bool {
    match event {
        // The check its answer is owed joins the queue, as after its folder was
        // renamed or left the scan and came back.
        ImportEvent::Scan(ScanEvent::FolderCandidate { candidate }) => {
            checks::join(context, queue, &candidate.key()).await;
        }
        ImportEvent::Scan(
            ScanEvent::CandidateDiscovered { candidate }
            | ScanEvent::CandidateBindingChanged { candidate },
        ) => checks::follow_check(context, queue, &candidate.key()).await,
        ImportEvent::Scan(ScanEvent::InvalidCandidate(candidate)) => {
            checks::follow_check(context, queue, &candidate.key()).await;
        }
        ImportEvent::Scan(
            ScanEvent::CandidateMetadataChanged { candidate_key }
            | ScanEvent::CandidateSkipChanged { candidate_key, .. }
            | ScanEvent::CandidateRemoved { candidate_key },
        ) => checks::follow_check(context, queue, &candidate_key).await,
        // Taken by an import, which says so once, in its first report: its
        // `Preparing`, sent before it writes anything.
        ImportEvent::ImportProgress {
            candidate_key,
            progress: ImportProgress::Preparing { .. },
        } => checks::follow_check(context, queue, &candidate_key).await,
        ImportEvent::ImportAwaitsPickCover { candidate_keys } => {
            for key in &candidate_keys {
                checks::follow_check(context, queue, key).await;
            }
        }
        // A scan that finds a folder as it was announces only that it ended,
        // which may be what a check that could not reach the folder waits for.
        ImportEvent::Scan(ScanEvent::Finished) => {
            checks::retry_unreached(queue);
            return false;
        }
        ImportEvent::Scan(ScanEvent::WatchedFoldersChanged { .. })
        | ImportEvent::ImportProgress { .. }
        | ImportEvent::IdentifyStateChanged { .. }
        | ImportEvent::SignalsUpdated { .. } => return false,
    }
    true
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
            end_unanswered(context, queue, settle_token, settling, index);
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
        let settled = settled_or_failed(&context, &answered, settle).await;
        (answered, settled)
    });
}

/// Store that the run at `index` ended with no answer, beside the queue's runs
/// and holding no slot. The run stays with the queue until its row says so.
fn end_unanswered(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    settling: &mut JoinSet<(AnsweredRun, Settled)>,
    index: usize,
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
        let end = async {
            crate::stored_end::store_end(
                &context.diagnostics,
                "End the identification of a run that did not answer",
                &ended.key,
                &closing,
                || context.import.end_identification_run(&ended.key, ended.run),
            )
            .await;
            Settled::RunEnded
        };
        let settled = settled_or_failed(&context, &ended, end).await;
        (ended, settled)
    });
}

#[cfg(test)]
#[path = "reactions_tests.rs"]
mod tests;
