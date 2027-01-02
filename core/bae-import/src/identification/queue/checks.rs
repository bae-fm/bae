//! The checks that stored answers are owed against their folders' pictures: a
//! queue of their own beside the runs. A check takes none of the queue's
//! slots, and nothing shows it as identifying.
//!
//! A check joins when a first answer is stored, as the library opens, and when
//! a run of its files ends having stored none. An identification of its files
//! replaces it, and a person's decision about them ends it: the decision's own
//! write deletes the mark that the check's write needs.
//!
//! A check's run asks no catalog what the first answer's run asked, which the
//! mark stores: it looks up what the pictures add.

use super::*;
use crate::tables::PictureCheck;
use futures_util::stream::FuturesUnordered;
use tokio::sync::oneshot;

/// One folder candidate whose stored answer is to be checked.
struct Check {
    candidate: FolderCandidate,
    identity: CandidateFiles,
    /// What the catalogs know the calls of every run of this check by.
    work: CallWork,
    /// Whether the stored answer picked one release.
    picked: bool,
    state: CheckState,
}

enum CheckState {
    Waiting,
    Running {
        run: IdentifyRunId,
        /// The mark the run is of.
        check_id: String,
    },
    Settling {
        run: IdentifyRunId,
        check_id: String,
        /// Tells the settle to give its answer up before it writes.
        abandon: CancellationToken,
    },
    /// Its run ended having said nothing, as one does whose folder cannot be
    /// reached: it waits for a scan to find the folder.
    Unreached,
}

impl Check {
    fn is_waiting(&self) -> bool {
        matches!(self.state, CheckState::Waiting)
    }
}

/// The checks on the queue.
#[derive(Default)]
pub(super) struct Checks {
    /// In the order they joined.
    checks: Vec<Check>,
    /// For each run of a check, what resolves once each of its pictures has
    /// been handed to the reader.
    handing_out: FuturesUnordered<oneshot::Receiver<()>>,
}

impl Checks {
    /// Wait until the run of one check has handed its pictures to the reader;
    /// `None` when none is handing any out.
    pub(super) async fn next_handed_out(&mut self) -> Option<()> {
        // A run that ends without handing its pictures out drops its end too.
        self.handing_out.next().await.map(|_dropped| ())
    }

    /// The work of every check of a folder that `shown` holds.
    pub(super) fn awaited_work<'a>(
        &'a self,
        shown: &'a [crate::CandidateKey],
    ) -> impl Iterator<Item = CallWork> + 'a {
        self.checks
            .iter()
            .filter(|check| shown.contains(&check.candidate.key()))
            .map(|check| check.work)
    }

    /// Whether no check is left that can go on: each waits for a scan to find
    /// its folder, or for the app to register its picture reader.
    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn is_idle(&self, reader_awaited: bool) -> bool {
        reader_awaited
            || self.checks.iter().all(|check| matches!(check.state, CheckState::Unreached))
    }

    /// Whether a run of a check of `key` is under way, its extraction under
    /// the key.
    pub(super) fn is_running(&self, key: &crate::CandidateKey) -> bool {
        self.checks.iter().any(|check| {
            matches!(check.state, CheckState::Running { .. }) && check.candidate.key() == *key
        })
    }

    fn index_of_key(&self, key: &crate::CandidateKey) -> Option<usize> {
        self.checks.iter().position(|check| check.candidate.key() == *key)
    }

    fn index_of_identity(&self, identity: &CandidateFiles) -> Option<usize> {
        self.checks.iter().position(|check| &check.identity == identity)
    }

    /// The waiting check of a folder that `shown` holds.
    fn shown_waiting(&self, shown: &[crate::CandidateKey]) -> Option<usize> {
        self.checks
            .iter()
            .position(|check| check.is_waiting() && shown.contains(&check.candidate.key()))
    }

    /// The waiting check to start next. With "Import automatically when
    /// identified" on (`imports`), the folders with one match go first; with
    /// it off, the folders without one do. Each of the two goes in the order
    /// it joined.
    fn next_waiting(&self, imports: bool) -> Option<usize> {
        self.checks
            .iter()
            .enumerate()
            .filter(|(_, check)| check.is_waiting())
            .min_by_key(|(index, check)| (check.picked != imports, *index))
            .map(|(index, _)| index)
    }
}

/// The candidate at `key` with the check that its stored answer is owed;
/// `None` when it can no longer be answered or is owed none.
async fn owed_check(
    context: &Context,
    key: &crate::CandidateKey,
) -> Result<Option<(FolderCandidate, PictureCheck)>, crate::ImportError> {
    let Some(candidate) = context.import.answerable_candidate(key).await? else {
        return Ok(None);
    };
    let owed = context.tables.load_picture_check(&candidate.files.content_hash()).await?;
    Ok(owed.map(|owed| (candidate, owed)))
}

/// Put the check that the stored answer of the candidate at `key` is owed on
/// the queue, or bring the one on it up to date with what is stored. An
/// identification of the same files decides the answer, so no check of them is
/// on the queue beside it. Where the files of the key's check have left the
/// key, their check goes on at another key that holds them.
pub(super) async fn join(context: &Context, queue: &mut Queue, key: &crate::CandidateKey) {
    if let Some(left) = join_at(context, queue, key).await {
        join_files(context, queue, &left).await;
    }
}

/// Join the check owed to the files `content_hash` where a scan holds them, as
/// after their folder was renamed, or after a run of them ended.
pub(super) async fn join_files(context: &Context, queue: &mut Queue, content_hash: &str) {
    match context.tables.owed_picture_checks(Some(content_hash)).await {
        Ok(keys) => {
            for key in &keys {
                join_at(context, queue, key).await;
            }
        }
        Err(error) => {
            record(context, "Read the folders that hold checked files", None, Err(error.into()));
        }
    }
}

/// [`join`] for the key alone. Returns the content hash of a check it took off
/// the key, whose files are stored there no more.
async fn join_at(
    context: &Context,
    queue: &mut Queue,
    key: &crate::CandidateKey,
) -> Option<String> {
    let owed = match owed_check(context, key).await {
        Ok(owed) => owed,
        Err(error) => {
            record(context, "Read the check a candidate is owed", Some(key), Err(error));
            return None;
        }
    };
    let identity = owed.as_ref().map(|(candidate, _)| CandidateFiles::of(candidate));
    // A check of other files of the key is of nothing stored any more.
    let mut left = None;
    if let Some(index) = queue.checks.index_of_key(key) {
        let held = &queue.checks.checks[index].identity;
        if identity.as_ref() != Some(held) {
            left = Some(held.content_hash.clone());
            drop_check(context, queue, index).await;
        }
    }
    let (Some((candidate, owed)), Some(identity)) = (owed, identity) else {
        return left;
    };
    match context.tables.files_being_identified(&identity).await {
        Ok(false) => {}
        Ok(true) => return left,
        Err(error) => {
            record(
                context,
                "Read whether checked files are being identified",
                Some(key),
                Err(error.into()),
            );
            return left;
        }
    }
    let Some(index) = queue.checks.index_of_identity(&identity) else {
        queue.checks.checks.push(Check {
            candidate,
            identity,
            work: context.catalogs.new_work(),
            picked: owed.pick.is_some(),
            state: CheckState::Waiting,
        });
        return left;
    };
    let check = &mut queue.checks.checks[index];
    let starts_again = match &check.state {
        CheckState::Unreached => true,
        CheckState::Running { check_id, .. } => *check_id != owed.check_id,
        // A settle's write is refused where the mark is another.
        CheckState::Waiting | CheckState::Settling { .. } => false,
    };
    if starts_again {
        stop(context, check).await;
        check.candidate = candidate;
        check.picked = owed.pick.is_some();
        check.state = CheckState::Waiting;
    }
    left
}

/// A decision reached the candidate at `key`: bring its check up to
/// date, where the queue has one.
pub(super) async fn follow_check(context: &Context, queue: &mut Queue, key: &crate::CandidateKey) {
    if queue.checks.index_of_key(key).is_some() {
        join(context, queue, key).await;
    }
}

/// Join each check that a closed library left owed.
pub(super) async fn join_owed(context: &Context, queue: &mut Queue) {
    match context.tables.owed_picture_checks(None).await {
        Ok(owed) => {
            for key in owed {
                join(context, queue, &key).await;
            }
        }
        Err(error) => {
            record(context, "Read the checks left owed", None, Err(error.into()));
        }
    }
}

/// Take off the queue each check whose files are being identified: the
/// identification decides their answer.
pub(super) async fn drop_replaced(context: &Context, queue: &mut Queue) {
    if queue.checks.checks.is_empty() {
        return;
    }
    let replaced = match context.tables.picture_checks_replaced().await {
        Ok(replaced) => replaced,
        Err(error) => {
            record(context, "Read which checks are replaced by a run", None, Err(error.into()));
            return;
        }
    };
    while let Some(index) =
        queue.checks.checks.iter().position(|check| replaced.contains(&check.identity.content_hash))
    {
        drop_check(context, queue, index).await;
    }
}

/// A scan ended: each check whose folder could not be reached waits to start
/// again, and ends as it did where the folder is still out of reach.
pub(super) fn retry_unreached(queue: &mut Queue) {
    for check in &mut queue.checks.checks {
        if matches!(check.state, CheckState::Unreached) {
            check.state = CheckState::Waiting;
        }
    }
}

/// Stop what `check` has going.
async fn stop(context: &Context, check: &Check) {
    match &check.state {
        CheckState::Running { run, .. } => {
            let key = check.candidate.key();
            record(
                context,
                "End a check against a folder's pictures",
                Some(&key),
                context.import.cancel_picture_check(&key, *run).await,
            );
        }
        CheckState::Settling { abandon, .. } => abandon.cancel(),
        CheckState::Waiting | CheckState::Unreached => {}
    }
}

/// Take the check at `index` off the queue, ending what it has going.
async fn drop_check(context: &Context, queue: &mut Queue, index: usize) {
    let check = queue.checks.checks.remove(index);
    stop(context, &check).await;
}

/// Stop every run of a check, at shutdown.
pub(super) async fn stop_all(context: &Context, queue: &Queue) {
    for check in &queue.checks.checks {
        stop(context, check).await;
    }
}

/// Start again, as a check, each check whose run is under way: what it asks has
/// changed since it started.
pub(super) async fn restart(context: &Context, queue: &mut Queue) {
    for check in &mut queue.checks.checks {
        if matches!(check.state, CheckState::Running { .. }) {
            stop(context, check).await;
            check.state = CheckState::Waiting;
        }
    }
}

/// Start the checks there is room for: at once the ones of folders a person
/// has open, and otherwise one at a time, each once the one before it has
/// handed its pictures to the reader.
pub(super) async fn fill(context: &Context, queue: &mut Queue) {
    loop {
        let index = match queue.checks.shown_waiting(&context.shown.now()) {
            Some(index) => index,
            None => {
                if !queue.checks.handing_out.is_empty()
                    || !queue.checks.checks.iter().any(Check::is_waiting)
                {
                    return;
                }
                match context.import.imports_when_identified().await {
                    Ok(imports) => queue.checks.next_waiting(imports).expect("a check waits"),
                    Err(error) => {
                        while let Some(index) =
                            queue.checks.checks.iter().position(Check::is_waiting)
                        {
                            fail_to_start(
                                context,
                                queue,
                                index,
                                "read which check goes first",
                                &error,
                            )
                            .await;
                        }
                        return;
                    }
                }
            }
        };
        start(context, queue, index).await;
    }
}

/// Start the run of the waiting check at `index`.
async fn start(context: &Context, queue: &mut Queue, index: usize) {
    let check = &queue.checks.checks[index];
    let (key, work) = (check.candidate.key(), check.work);
    let (candidate, owed) = match owed_check(context, &key).await {
        Ok(Some((candidate, owed))) if CandidateFiles::of(&candidate) == check.identity => {
            (candidate, owed)
        }
        // A decision ended the check, or the files are others at this key.
        Ok(_) => {
            let gone = queue.checks.checks.remove(index);
            join_files(context, queue, &gone.identity.content_hash).await;
            return;
        }
        Err(error) => {
            fail_to_start(context, queue, index, "read the check", &error).await;
            return;
        }
    };
    let CandidateRunStart { choices, title_search } =
        match candidate_run_start(context, &candidate).await {
            Ok(start) => start,
            Err(error) => {
                fail_to_start(context, queue, index, "read what the check runs from", &error).await;
                return;
            }
        };
    let class = CallClass::of_work(CallPriority::Deferred, work);
    info!("identification: checking {key}'s answer against its pictures");
    let run = context.import.new_identification_run();
    let (handed_out, handing_out) = oneshot::channel();
    let started = context
        .import
        .start_picture_check(run, candidate, class, choices, title_search, owed.asked, handed_out)
        .await;
    let error = match started {
        Ok(true) => {
            let check = &mut queue.checks.checks[index];
            check.picked = owed.pick.is_some();
            check.state = CheckState::Running { run, check_id: owed.check_id };
            queue.checks.handing_out.push(handing_out);
            return;
        }
        Ok(false) => {
            crate::ImportError::Internal { detail: "no catalog is switched on to ask".to_string() }
        }
        Err(error) => error,
    };
    fail_to_start(context, queue, index, "start the check's run", &error).await;
}

/// [`fail`] for a check whose run could not start.
async fn fail_to_start(
    context: &Context,
    queue: &mut Queue,
    index: usize,
    doing: &str,
    error: &crate::ImportError,
) {
    let check = queue.checks.checks.remove(index);
    let failure = crate::SaveFailure::NotWritten { error: format!("could not {doing}: {error}") };
    fail(context, &check, None, failure).await;
}

/// Record that bae failed `check`, which the queue no longer holds, as its
/// candidate's identification, so that its pane shows the failure and Retry
/// identifies it again. The mark stays. Nothing is recorded once the check is
/// owed no more: the mark `check_id` names, or, where no run of it started,
/// any.
async fn fail(
    context: &Context,
    check: &Check,
    check_id: Option<String>,
    failure: crate::SaveFailure,
) {
    let key = check.candidate.key();
    record(
        context,
        "Record that a check against a folder's pictures failed",
        Some(&key),
        context.import.fail_picture_check(&key, &check.identity, check_id, failure).await,
    );
}

/// One report of the run of a check; a run that no check on the queue names
/// is nothing to this.
pub(super) fn advance(
    context: &Context,
    queue: &mut Queue,
    settle_token: &CancellationToken,
    checking: &mut JoinSet<(IdentifyRunId, CheckSettled)>,
    key: &crate::CandidateKey,
    run: IdentifyRunId,
    report: RunReport,
) {
    let Some(check) = queue.checks.checks.iter_mut().find(|check| {
        matches!(check.state, CheckState::Running { run: running, .. } if running == run)
            && check.candidate.key() == *key
    }) else {
        return;
    };
    let answer = match report {
        RunReport::Unanswered(IdentifyState::Idle) => {
            check.state = CheckState::Unreached;
            return;
        }
        RunReport::Unanswered(_) => return,
        RunReport::Answered(answer) => answer,
    };
    let CheckState::Running { check_id, .. } =
        std::mem::replace(&mut check.state, CheckState::Waiting)
    else {
        unreachable!("the check was found running");
    };
    // The run ended on its own; only its extraction may still be working.
    context.import.cancel_candidate_extraction(key);
    let abandon = settle_token.child_token();
    check.state =
        CheckState::Settling { run, check_id: check_id.clone(), abandon: abandon.clone() };
    let candidate = check.candidate.clone();
    let context = context.clone();
    #[expect(
        clippy::disallowed_methods,
        reason = "the settle catches its own panic, and the queue joins every settle in its set and tells of a failed join"
    )]
    checking.spawn(async move {
        let settled = settle_check(&context, &candidate, run, check_id, answer, &abandon).await;
        (run, settled)
    });
}

/// What one settled check does to the queue, and the import it starts.
pub(super) async fn finish(
    context: &Context,
    queue: &mut Queue,
    fetch_token: &CancellationToken,
    fetching: &mut JoinSet<()>,
    run: IdentifyRunId,
    settled: CheckSettled,
) {
    let index = queue.checks.checks.iter().position(|check| {
        matches!(check.state, CheckState::Settling { run: settling, .. } if settling == run)
    });
    let Some(index) = index else {
        // The queue dropped the check after the write of its pick had begun. A
        // stored match still gets its cover, and the cover's row says what may
        // import it.
        if let CheckSettled::Stored { cover: Some(cover), .. } = settled {
            fetch_cover(context, fetch_token, fetching, cover);
        }
        return;
    };
    let check = queue.checks.checks.remove(index);
    let key = check.candidate.key();
    match settled {
        CheckSettled::Stored { picked_unattended, cover, cover_under_way } => {
            info!("identification: checked {key}'s answer against its pictures");
            match cover {
                Some(cover) => fetch_cover(context, fetch_token, fetching, cover),
                None if picked_unattended && !cover_under_way => {
                    context.import.import_when_identified(&key, false, true).await;
                }
                None => {}
            }
        }
        CheckSettled::Failed(failure) => {
            let CheckState::Settling { ref check_id, .. } = check.state else {
                unreachable!("the check was found settling");
            };
            fail(context, &check, Some(check_id.clone()), failure).await;
        }
        // The mark the run was of is gone or is another, which is a check of
        // its own.
        CheckSettled::Refused => {
            let CheckState::Settling { check_id, .. } = check.state else {
                unreachable!("the check was found settling");
            };
            match owed_check(context, &key).await {
                Ok(Some((_, owed))) if owed.check_id != check_id => {
                    join(context, queue, &key).await;
                }
                Ok(_) => {
                    info!("identification: the check of {key}'s answer was refused");
                }
                Err(error) => {
                    record(context, "Read the check a candidate is owed", Some(&key), Err(error));
                }
            }
        }
        CheckSettled::Abandoned => {
            info!("identification: the check of {key}'s answer was given up");
        }
    }
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
