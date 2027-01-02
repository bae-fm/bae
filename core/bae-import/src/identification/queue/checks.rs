//! The checks that stored answers are owed against their folders' pictures: a
//! queue of their own beside the runs. A check takes none of the queue's
//! slots, and nothing shows it as identifying.
//!
//! The queue is the rows of `import_candidate_picture_check`. The write that
//! stores a first answer writes a row, and an identification of the files
//! replaces the check while it runs. A person's decision about them ends it: the
//! decision's own write deletes the row, which the check's write needs. The loop
//! keeps in memory the checks that it has started, and reads the rows for the
//! next one.
//!
//! A check's run asks no catalog what the first answer's run asked, which the
//! row stores: it looks up what the pictures add.

use super::*;
use crate::stored_end::store_end;
use crate::tables::{
    DamagedCheck, NextCheck, ScannedBefore, StartedCheck, StartedCheckNow, WaitingCheck,
};
use futures_util::stream::FuturesUnordered;
use tokio::sync::oneshot;

/// One check that the loop has started.
struct Check {
    started: StartedCheck,
    /// What its run reads; `None` for one whose row or candidate could not be
    /// read.
    of: Option<CheckedFolder>,
    run: IdentifyRunId,
    /// What the catalogs know the calls of its run by.
    work: CallWork,
    state: CheckState,
}

/// The folder that the run of a check reads.
struct CheckedFolder {
    candidate: FolderCandidate,
    scanned: ScannedBefore,
}

enum CheckState {
    Running,
    /// Its answer is settled, or what stopped it is stored.
    Settling {
        /// Tells the settle to give its answer up before it writes.
        abandon: CancellationToken,
    },
}

/// What the loop keeps of the checks in memory.
#[derive(Default)]
pub(super) struct Checks {
    started: Vec<Check>,
    /// For each run of a check, what resolves once each of its pictures has
    /// been handed to the reader.
    handing_out: FuturesUnordered<oneshot::Receiver<()>>,
    /// Whether the rows may have changed since the loop last compared the
    /// started checks with them.
    rows_changed: bool,
    /// Whether the loop is to look for a check to start: from a change that may
    /// have left one waiting until it finds none that it has room for.
    look_for_waiting: bool,
    /// Whether the store failed the last read of the rows, so the loop reads
    /// them again after [`WRITE_AGAIN_AFTER`] if nothing wakes it sooner.
    read_failed: bool,
}

impl Checks {
    /// Checks of a library that opens, which looks for the ones left owed.
    pub(super) fn of_an_opened_library() -> Self {
        Self { look_for_waiting: true, ..Self::default() }
    }

    /// Something other than a check may have changed the rows.
    pub(super) fn follow_rows(&mut self) {
        self.rows_changed = true;
        self.look_for_waiting = true;
    }

    /// Whether the store failed the last read of the rows.
    pub(super) fn read_failed(&self) -> bool {
        self.read_failed
    }

    /// Wait until the run of one check has handed its pictures to the reader,
    /// which makes room for the next; `None` when none is handing any out.
    pub(super) async fn next_handed_out(&mut self) -> Option<()> {
        // A run that ends without handing its pictures out drops its end too.
        self.handing_out.next().await.map(|_dropped| self.look_for_waiting = true)
    }

    /// The work of every started check of a folder that `shown` holds.
    pub(super) fn awaited_work<'a>(
        &'a self,
        shown: &'a [crate::CandidateKey],
    ) -> impl Iterator<Item = CallWork> + 'a {
        self.started
            .iter()
            .filter(|check| shown.contains(&check.started.key))
            .map(|check| check.work)
    }

    /// Whether no check can go on: none is started and none waits, or the
    /// started ones wait for the app to register its picture reader.
    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn is_idle(&self, reader_awaited: bool) -> bool {
        !self.rows_changed
            && !self.look_for_waiting
            && (reader_awaited || (self.started.is_empty() && self.handing_out.is_empty()))
    }

    /// Whether a run of a check of `key` is under way, its extraction under
    /// the key.
    pub(super) fn is_running(&self, key: &crate::CandidateKey) -> bool {
        self.started
            .iter()
            .any(|check| matches!(check.state, CheckState::Running) && check.started.key == *key)
    }

    /// Note whether a read of the rows failed, and report the first of the
    /// failures in a row.
    fn note_read<T>(
        &mut self,
        context: &Context,
        operation: &'static str,
        read: Result<T, crate::ImportError>,
    ) -> Option<T> {
        let failed_before = std::mem::replace(&mut self.read_failed, read.is_err());
        match read {
            Ok(read) => Some(read),
            Err(error) => {
                if !failed_before {
                    record(context, operation, None, Err(error));
                }
                None
            }
        }
    }
}

/// Stop each started check that its row names no more, or whose files another
/// run or folder decides now. An answer being settled is given up where it is
/// still owed; otherwise its own write has landed or is refused.
async fn follow(context: &Context, queue: &mut Queue) {
    if !std::mem::take(&mut queue.checks.rows_changed) || queue.checks.started.is_empty() {
        return;
    }
    let started = queue.checks.started.iter().map(|check| check.started.clone()).collect();
    let now = context.tables.started_picture_checks(started).await.map_err(Into::into);
    let now = queue.checks.note_read(context, "Read what the started checks are owed", now);
    let Some(now) = now else {
        queue.checks.rows_changed = true;
        return;
    };
    for (check, now) in std::mem::take(&mut queue.checks.started).into_iter().zip(now) {
        match (now, &check.state) {
            (StartedCheckNow::Displaced | StartedCheckNow::Gone, CheckState::Running) => {
                stop(context, &check).await;
                continue;
            }
            (StartedCheckNow::Displaced, CheckState::Settling { abandon }) => abandon.cancel(),
            (StartedCheckNow::Gone, CheckState::Settling { .. }) | (StartedCheckNow::Owed, _) => {}
        }
        queue.checks.started.push(check);
    }
}

/// Stop each started check of `files`, which an identification is about to
/// start for: the two would run under one key, and the identification decides
/// what the check would.
pub(super) async fn give_way(context: &Context, queue: &mut Queue, files: &CandidateFiles) {
    for check in std::mem::take(&mut queue.checks.started) {
        let gives_way = check.started.files.content_hash == files.content_hash;
        if gives_way {
            stop(context, &check).await;
        }
        if !gives_way || matches!(check.state, CheckState::Settling { .. }) {
            queue.checks.started.push(check);
        }
    }
}

/// Stop what `check` has going.
async fn stop(context: &Context, check: &Check) {
    match &check.state {
        CheckState::Running => {
            let key = &check.started.key;
            record(
                context,
                "End a check against a folder's pictures",
                Some(key),
                context.import.cancel_picture_check(key, check.run).await,
            );
        }
        CheckState::Settling { abandon } => abandon.cancel(),
    }
}

/// Stop every run of a check, at shutdown.
pub(super) async fn stop_all(context: &Context, queue: &Queue) {
    for check in &queue.checks.started {
        stop(context, check).await;
    }
}

/// Start again, as a check, each check whose run is under way: what it asks has
/// changed since it started.
pub(super) async fn restart(context: &Context, queue: &mut Queue) {
    for check in std::mem::take(&mut queue.checks.started) {
        match check.state {
            CheckState::Running => stop(context, &check).await,
            CheckState::Settling { .. } => queue.checks.started.push(check),
        }
    }
    queue.checks.look_for_waiting = true;
}

/// Start the checks there is room for: at once the ones of folders a person
/// has open, and otherwise one at a time, each once the one before it has
/// handed its pictures to the reader.
pub(super) async fn fill(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckEnd)>,
) {
    follow(context, queue).await;
    while queue.checks.look_for_waiting && !queue.checks.rows_changed {
        let next = next_check(context, queue).await;
        let Some(next) = queue.checks.note_read(context, "Read the next check to start", next)
        else {
            return;
        };
        match next {
            Some(NextCheck::Waiting(check)) => {
                start(context, queue, settle_token, checking, *check).await;
            }
            Some(NextCheck::Damaged { check, error }) => {
                let why = format!("could not read the check: {error}");
                record(
                    context,
                    "Read a check against a folder's pictures",
                    Some(&check.key),
                    Err(error.into()),
                );
                end_damaged(context, queue, settle_token, checking, check, why);
            }
            None => queue.checks.look_for_waiting = false,
        }
    }
}

/// The next check to start. With "Import automatically when identified" on,
/// the folders with one match go first; with it off, the folders without one
/// do.
async fn next_check(
    context: &Context,
    queue: &Queue,
) -> Result<Option<NextCheck>, crate::ImportError> {
    let picked_first = match queue.checks.handing_out.is_empty() {
        true => Some(context.import.imports_when_identified().await?),
        false => None,
    };
    let started = queue.checks.started.iter().map(|check| check.started.check_id.clone()).collect();
    let shown = context.shown.now();
    Ok(context.tables.next_picture_check(shown, started, picked_first).await?)
}

/// Start the run of the check that `waiting` holds.
async fn start(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckEnd)>,
    waiting: WaitingCheck,
) {
    let WaitingCheck { candidate, check: owed, scanned } = waiting;
    let key = candidate.key();
    let started = StartedCheck {
        check_id: owed.check_id,
        key: key.clone(),
        files: CandidateFiles::of(&candidate),
    };
    let (run, work) = (context.import.new_identification_run(), context.catalogs.new_work());
    let class = CallClass::of_work(CallPriority::Deferred, work);
    info!("identification: checking {key}'s answer against its pictures");
    let (handed_out, handing_out) = oneshot::channel();
    let failed = match candidate_run_start(context, &candidate).await {
        Err(error) => ("read what the check runs from", error),
        Ok(CandidateRunStart { choices, title_search }) => {
            let started_run = context
                .import
                .start_picture_check(
                    run,
                    candidate.clone(),
                    class,
                    choices,
                    title_search,
                    owed.asked,
                    handed_out,
                )
                .await;
            let error = match started_run {
                Ok(true) => {
                    let of = Some(CheckedFolder { candidate, scanned });
                    let state = CheckState::Running;
                    queue.checks.started.push(Check { started, of, run, work, state });
                    queue.checks.handing_out.push(handing_out);
                    return;
                }
                Ok(false) => crate::ImportError::Internal {
                    detail: "no catalog is switched on to ask".to_string(),
                },
                Err(error) => error,
            };
            ("start the check's run", error)
        }
    };
    let (doing, error) = failed;
    let failure = crate::SaveFailure::NotWritten { error: format!("could not {doing}: {error}") };
    let check = Check { started, of: None, run, work, state: CheckState::Running };
    settle_stop(context, queue, settle_token, checking, check, Stopped::Failed(failure));
}

/// End the check whose row, or whose candidate's, can't be read, as `why`
/// says. It fails as its candidate's identification; where the candidate itself
/// can't be read, which shows nothing, it waits for a scan to store it again.
fn end_damaged(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckEnd)>,
    damaged: DamagedCheck,
    why: String,
) {
    let DamagedCheck { check_id, content_hash, key, files } = damaged;
    let stopped = match files {
        Some(_) => Stopped::Failed(crate::SaveFailure::NotWritten { error: why }),
        None => Stopped::Unreached(None),
    };
    let files = files.unwrap_or(CandidateFiles { content_hash, file_edit_revision: 0 });
    let check = Check {
        started: StartedCheck { check_id, key, files },
        of: None,
        run: context.import.new_identification_run(),
        work: context.catalogs.new_work(),
        state: CheckState::Running,
    };
    settle_stop(context, queue, settle_token, checking, check, stopped);
}

/// What stopped a check, which stays owed.
enum Stopped {
    /// Its run ended having said nothing, as one does whose folder can't be
    /// reached: it waits for a scan to find the folder, one that ends after the
    /// folder was as the check's run found it.
    Unreached(Option<ScannedBefore>),
    /// bae failed it, which its candidate's pane shows, and Retry identifies the
    /// candidate again.
    Failed(crate::SaveFailure),
}

/// How a check ended, as the loop hears it once that is stored.
pub(super) enum CheckEnd {
    /// The check's answer is stored.
    Stored { picked_unattended: bool, cover_to_fetch: bool },
    /// The row says what stopped the check.
    Stopped,
    /// What stopped the check is not stored: the queue gave the check up or the
    /// library closes, or what it stores of the candidate is damaged, which is
    /// reported.
    Unstored,
    /// The write refused the answer: the check is owed no more, or the
    /// candidate can no longer be answered as these files.
    Refused,
    /// The answer was given up with no write asked for.
    Abandoned,
}

/// Store what stopped the check `started`.
async fn store_stop(
    context: &Context,
    started: &StartedCheck,
    stopped: Stopped,
    closing: &CancellationToken,
) -> CheckEnd {
    let StartedCheck { check_id, key, files } = started;
    let stored = store_end(
        &context.diagnostics,
        "Record what stopped a check against a folder's pictures",
        key,
        closing,
        || async {
            match &stopped {
                Stopped::Unreached(scanned) => {
                    let hash = &files.content_hash;
                    context.tables.leave_check_for_a_scan(hash, check_id, scanned.clone()).await
                }
                Stopped::Failed(failure) => {
                    context.import.fail_picture_check(key, files, check_id, failure.clone()).await
                }
            }
        },
    )
    .await;
    stored.map_or(CheckEnd::Unstored, |()| CheckEnd::Stopped)
}

/// Store what stopped `check`, beside the queue.
fn settle_stop(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckEnd)>,
    check: Check,
    stopped: Stopped,
) {
    let (context, started) = (context.clone(), check.started.clone());
    settle(queue, settle_token, checking, check, |closing| async move {
        store_stop(&context, &started, stopped, &closing).await
    });
}

/// Run `end`, which stores how `check` ended, beside the queue. The check stays
/// with the queue until then.
fn settle<End>(
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckEnd)>,
    mut check: Check,
    end: impl FnOnce(CancellationToken) -> End,
) where
    End: std::future::Future<Output = CheckEnd> + Send + 'static,
{
    let abandon = settle_token.child_token();
    check.state = CheckState::Settling { abandon: abandon.clone() };
    let (run, end) = (check.run, end(abandon));
    queue.checks.started.push(check);
    #[expect(
        clippy::disallowed_methods,
        reason = "the settle catches its own panic, and the queue joins every settle in its set and tells of a failed join"
    )]
    checking.spawn(async move { (run, end.await) });
}

/// One report of the run of a check; a run that no started check names is
/// nothing to this.
pub(super) fn advance(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckEnd)>,
    key: &crate::CandidateKey,
    run: IdentifyRunId,
    report: RunReport,
) {
    let started = &mut queue.checks.started;
    let Some(index) = started.iter().position(|check| {
        matches!(check.state, CheckState::Running) && check.run == run && check.started.key == *key
    }) else {
        return;
    };
    let answer = match report {
        RunReport::Unanswered(IdentifyState::Idle) => {
            let check = started.remove(index);
            let stopped = Stopped::Unreached(check.of.as_ref().map(|of| of.scanned.clone()));
            settle_stop(context, queue, settle_token, checking, check, stopped);
            return;
        }
        RunReport::Unanswered(_) => return,
        RunReport::Answered(answer) => answer,
    };
    let check = started.remove(index);
    // The run ended on its own; only its extraction may still be working.
    context.import.cancel_candidate_extraction(key);
    let (context, started) = (context.clone(), check.started.clone());
    let of = check.of.as_ref().expect("a check that runs has read its candidate");
    let candidate = of.candidate.clone();
    settle(queue, settle_token, checking, check, |closing| async move {
        let check_id = started.check_id.clone();
        match settle_check(&context, &candidate, run, check_id, answer, &closing).await {
            CheckSettled::Stored { picked_unattended, cover_to_fetch } => {
                CheckEnd::Stored { picked_unattended, cover_to_fetch }
            }
            CheckSettled::Failed(failure) => {
                store_stop(&context, &started, Stopped::Failed(failure), &closing).await
            }
            CheckSettled::Refused => CheckEnd::Refused,
            CheckSettled::Abandoned => CheckEnd::Abandoned,
        }
    });
}

/// What one ended check does to the queue, and the import it starts.
pub(super) async fn finish(
    context: &Context,
    queue: &mut Queue,
    run: IdentifyRunId,
    end: CheckEnd,
) {
    // A stored match gets its cover, and the cover's row says what may import
    // it.
    queue.look_for_covers |= matches!(end, CheckEnd::Stored { cover_to_fetch: true, .. });
    let started = &mut queue.checks.started;
    let Some(index) = started.iter().position(|check| check.run == run) else {
        return;
    };
    let given_up = match &started[index].state {
        CheckState::Settling { abandon } => abandon.is_cancelled(),
        CheckState::Running => unreachable!("a check that ended was settling"),
    };
    if matches!(end, CheckEnd::Unstored) && !given_up {
        // The store holds damage, which each run of the check would meet again:
        // the check stays with the queue, which so doesn't start it.
        return;
    }
    let key = started.remove(index).started.key;
    queue.checks.look_for_waiting = true;
    match end {
        CheckEnd::Stored { picked_unattended, cover_to_fetch } => {
            info!("identification: checked {key}'s answer against its pictures");
            if picked_unattended && !cover_to_fetch {
                context.import.import_when_identified(&key, false, true).await;
            }
        }
        CheckEnd::Stopped => {
            info!("identification: the check of {key}'s answer stopped and is still owed");
        }
        CheckEnd::Refused => {
            info!("identification: the check of {key}'s answer was refused");
        }
        CheckEnd::Abandoned | CheckEnd::Unstored => {
            info!("identification: the check of {key}'s answer was given up");
        }
    }
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
