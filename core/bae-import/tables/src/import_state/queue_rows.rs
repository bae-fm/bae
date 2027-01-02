//! The identification queue: the rows of `import_candidate_standing` that say
//! `queued`, which are its tasks and the only place they are kept.
//!
//! Whoever asks for an identification writes the candidate's row in the write
//! that asks: a person's request ([`ImportTables::ask_identification`]), and the
//! scan or the combine that finds a release while identification runs on its
//! own ([`admit_found_on`]). Whatever ends or replaces the wait writes the same
//! row, so the last of them is what happens. The queue's loop takes the next
//! row ([`ImportTables::take_next_identification`]), which puts its run on the
//! row in the same write, and a run starts only while the row still names it.
//!
//! Candidates with the same files are copies: the run of one answers them all,
//! because the answer is stored for the files. While one of them has a run, the
//! others wait for its answer, and the write that ends the run says what
//! becomes of them ([`follow_run_s_end_on`]).
//! Its columns are in `standing_rows.sql`.

use super::standing_rows::{change_identification_on, change_own_identification_on};
use super::*;
use bae_import_base::candidate_standing::{
    IdentificationChange, IdentificationMove, IdentificationStage, QueuePlace, StoredIdentification,
};
use bae_import_base::folder_scanner::FolderCandidate;
use bae_import_base::{Admission, CandidateFiles, IdentifyRunId, SaveFailure};
use bae_store::database_failure::{DatabaseFailure, FailedDatabaseCall as _};
use bae_store::{statement_optional, statement_row, statement_rows};

/// What a write that finds releases does with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundReleases {
    /// Put each on the identification queue: identification runs on its own.
    Identify,
    /// Leave each for a person to identify.
    Leave,
}

// The places of the queue that are nearest its front and its back.
coven::read!(
    QueueEnds { first: Option<i64>, last: Option<i64> },
    r#"
    SELECT
        (SELECT MIN(standing.queue_place) FROM import_candidate_standing AS standing
            WHERE standing.queue_place IS NOT NULL) AS first,
        (SELECT MAX(standing.queue_place) FROM import_candidate_standing AS standing
            WHERE standing.queue_place IS NOT NULL) AS last
"#
);

/// A place behind every other of its admission.
fn place_behind_on(sql: &WriteContext<'_>) -> Result<QueuePlace, DbError> {
    let last = statement_row(sql, &QueueEndsParams {})?.last.unwrap_or(0);
    Ok(QueuePlace::of_number(last.max(0) + 1))
}

/// A place ahead of every other.
fn place_in_front_on(sql: &WriteContext<'_>) -> Result<QueuePlace, DbError> {
    let first = statement_row(sql, &QueueEndsParams {})?.first.unwrap_or(0);
    Ok(QueuePlace::of_number(first.min(0) - 1))
}

// The candidates whose identification of these files is in flight: waiting, in
// the order the queue takes them, then those with a run.
coven::read!(
    CopiesInFlight(content_hash: &'p str, file_edit_revision: i64) { candidate_key: CandidateKey },
    r#"
    SELECT copy.candidate_key
    FROM import_candidate_standing AS copy
    WHERE copy.content_hash = :content_hash AND copy.file_edit_revision = :file_edit_revision
        AND copy.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
    ORDER BY copy.queue_place IS NULL, copy.queue_place > 0, copy.admission DESC,
        copy.queue_place, copy.candidate_key
"#
);

fn copies_in_flight_on(
    sql: &impl bae_store::ReadStatements,
    files: &CandidateFiles,
) -> Result<Vec<CandidateKey>, DbError> {
    let request = CopiesInFlightParams {
        content_hash: &files.content_hash,
        file_edit_revision: to_i64(files.file_edit_revision, "a file edit revision")?,
    };
    Ok(statement_rows(sql, &request)?.into_iter().map(|row| row.candidate_key).collect())
}

/// Put `key` on the queue for `files`, behind the others of `admission`.
/// Returns the copies that waited for the answer of a run it replaced.
fn admit_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    files: &CandidateFiles,
    admission: Admission,
) -> Result<Vec<CandidateKey>, DbError> {
    let place = place_behind_on(sql)?;
    let admit = IdentificationChange::Admit { files: files.clone(), admission, place };
    Ok(change_identification_on(sql, key, &admit)?.copies)
}

/// Put `key` on the queue as a person's request, and each copy being
/// identified behind it as one too. Returns the keys it queued.
fn request_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    files: &CandidateFiles,
) -> Result<Vec<CandidateKey>, DbError> {
    let copies = copies_in_flight_on(sql, files)?;
    let mut queued = vec![key.clone()];
    queued.extend(copies.into_iter().filter(|copy| copy != key));
    for key in &queued {
        admit_on(sql, key, files, Admission::Requested)?;
    }
    Ok(queued)
}

/// [`ImportTables::ask_identification`], inside the caller's write.
pub(super) fn ask_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
) -> Result<Vec<CandidateKey>, bae_import_base::ImportError> {
    let entry = crate::release_groupings::require_workable_on(sql, key)?;
    entry.standing().editable()?;
    if entry.skipped {
        return Ok(Vec::new());
    }
    Ok(request_on(sql, key, &CandidateFiles::of(&entry.candidate))?)
}

/// Put each of `keys` that the caller's write found as a release on the queue
/// as an automatic admission, but for one that cannot be identified, one whose
/// files already have a stored answer, such as a folder renamed after it was
/// identified, and one being identified as these files already. The write has
/// stored every entry it stores.
pub(crate) fn admit_found_on<'a>(
    sql: &WriteContext<'_>,
    found: FoundReleases,
    keys: impl IntoIterator<Item = &'a CandidateKey>,
) -> Result<(), DbError> {
    if found == FoundReleases::Leave {
        return Ok(());
    }
    for key in keys {
        let Some(entry) = crate::release_groupings::load_candidate_entry_on(sql, key)?
            .filter(crate::CandidateEntry::identifiable)
        else {
            continue;
        };
        let files = CandidateFiles::of(&entry.candidate);
        if super::verdict_rows::answered_on(sql, &files)? {
            continue;
        }
        let held = super::load_standing_on(sql, key)?.identification;
        if held.is_some_and(|held| held.files == files && held.stage.in_flight()) {
            continue;
        }
        admit_on(sql, key, &files, Admission::Automatic)?;
    }
    Ok(())
}

/// End, inside the caller's write, `candidate_key`'s identification and its
/// typed search unless they are of `held` — the files the write leaves the
/// scan holding the candidate with, `None` for a write that leaves the scan
/// without it.
pub fn end_file_work_unless_of_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    held: Option<&CandidateFiles>,
) -> Result<(), DbError> {
    super::search_rows::end_search_unless_of_on(sql, candidate_key, held)?;
    change_identification_on(
        sql,
        candidate_key,
        &IdentificationChange::ScanHolds { files: held.cloned() },
    )?;
    Ok(())
}

/// [`end_file_work_unless_of_on`] for a scan's write that has stored
/// `candidate_key` as a release with the files `held`: a candidate that waits
/// on the queue for other files, and can still be identified, waits for these,
/// behind the others of its admission.
pub(crate) fn follow_scan_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    held: &CandidateFiles,
) -> Result<(), DbError> {
    let waiting = match super::load_standing_on(sql, candidate_key)?.identification {
        Some(StoredIdentification {
            files,
            stage: IdentificationStage::Queued { admission, .. },
        }) if files != *held => Some(admission),
        _ => None,
    };
    if let Some(admission) = waiting {
        let identifiable = crate::release_groupings::load_candidate_entry_on(sql, candidate_key)?
            .is_some_and(|entry| entry.identifiable());
        if identifiable {
            admit_on(sql, candidate_key, held, admission)?;
        }
    }
    end_file_work_unless_of_on(sql, candidate_key, Some(held))
}

/// What becomes of the copies that waited for the answer of a run that ended.
enum CopiesAfter {
    /// The run answered for them too, or its answer was given up.
    Answered,
    /// Their identification failed with the run's.
    Failed(SaveFailure),
    /// The run ended without an answer for them: they have waited for it, so
    /// they go to the front of the queue.
    InFront,
}

/// Apply to the copies of `key`, inside the write that made `change` to it,
/// what the end of its run means for them. Returns the copies.
pub(super) fn follow_run_s_end_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    change: &IdentificationChange,
    moved: &IdentificationMove,
) -> Result<Vec<CandidateKey>, DbError> {
    let Some(before) = &moved.before else {
        return Ok(Vec::new());
    };
    let kept = moved.after.as_ref().is_some_and(|after| after.stage.run() == before.stage.run());
    if before.stage.run().is_none() || kept {
        return Ok(Vec::new());
    }
    let after = match change {
        IdentificationChange::AnswerEnded { .. } => CopiesAfter::Answered,
        IdentificationChange::AnswerFailed { failure, .. }
        | IdentificationChange::StartFailed { failure, .. } => CopiesAfter::Failed(failure.clone()),
        IdentificationChange::RunEnded { .. }
        | IdentificationChange::Ended
        | IdentificationChange::ScanHolds { .. } => CopiesAfter::InFront,
        IdentificationChange::Admit { files, .. } if *files != before.files => CopiesAfter::InFront,
        // A request moves the copies itself, and a cancel ends them itself.
        IdentificationChange::Admit { .. } | IdentificationChange::Cancelled => {
            return Ok(Vec::new())
        }
        IdentificationChange::Move { .. }
        | IdentificationChange::Withdraw
        | IdentificationChange::Taken { .. }
        | IdentificationChange::RunStarted { .. }
        | IdentificationChange::RunAnswered { .. }
        | IdentificationChange::WaitFailed { .. }
        | IdentificationChange::CheckFailed { .. }
        | IdentificationChange::ImportAsked => return Ok(Vec::new()),
    };
    let copies: Vec<CandidateKey> =
        copies_in_flight_on(sql, &before.files)?.into_iter().filter(|copy| copy != key).collect();
    // Each takes the place ahead of every other, so the last goes first.
    for copy in copies.iter().rev() {
        let change = match &after {
            CopiesAfter::Answered => IdentificationChange::Withdraw,
            CopiesAfter::Failed(failure) => {
                IdentificationChange::WaitFailed { failure: failure.clone() }
            }
            CopiesAfter::InFront => IdentificationChange::Move { place: place_in_front_on(sql)? },
        };
        change_own_identification_on(sql, copy, &change)?;
    }
    Ok(copies)
}

/// What the queue found when it looked for the next candidate to identify.
#[derive(Debug)]
pub enum NextIdentification {
    /// It took this one, whose row names the run.
    Taken(TakenIdentification),
    /// What the library stores of the candidate at `key` is damaged, as
    /// `error` says. Its identification failed with that, so it waits no more.
    Damaged { key: CandidateKey, error: DbError },
}

#[cfg(any(test, feature = "test-utils"))]
impl NextIdentification {
    /// The candidate the queue took, for a test that damaged none.
    #[track_caller]
    pub fn taken(self) -> TakenIdentification {
        match self {
            Self::Taken(taken) => taken,
            Self::Damaged { key, error } => panic!("{key} is damaged: {error}"),
        }
    }
}

/// A candidate the queue took, and the admission that put it there.
#[derive(Debug, Clone)]
pub struct TakenIdentification {
    pub candidate: FolderCandidate,
    pub files: CandidateFiles,
    pub admission: Admission,
}

// The next candidate to identify, of those at `keys`, or of all for `NULL`:
// one that waits, no run being under way for its files.
coven::read!(
    NextWaiting(keys: Option<String>) { candidate_key: CandidateKey },
    r#"
    SELECT waiting.candidate_key
    FROM import_candidate_standing AS waiting
    WHERE waiting.identification = 'queued' AND waiting.identify_run IS NULL
        AND (:keys IS NULL OR waiting.candidate_key IN (
            SELECT unhex(asked.value) FROM json_each(:keys) AS asked))
        AND NOT EXISTS (
            SELECT 1 FROM import_candidate_standing AS copy
            WHERE copy.content_hash = waiting.content_hash
                AND copy.file_edit_revision = waiting.file_edit_revision
                AND copy.identify_run IS NOT NULL)
    ORDER BY waiting.queue_place > 0, waiting.admission DESC, waiting.queue_place
    LIMIT 1
"#
);

/// The next candidate to identify: one of `shown`, which the person has open,
/// else the first in the queue's order.
fn next_waiting_on(
    sql: &WriteContext<'_>,
    shown: &[CandidateKey],
) -> Result<Option<CandidateKey>, DbError> {
    let next = |keys| {
        let next = statement_optional(sql, &NextWaitingParams { keys })?;
        Ok::<_, DbError>(next.map(|row| row.candidate_key))
    };
    if !shown.is_empty() {
        if let Some(key) = next(Some(crate::key_hex_list(shown.iter())))? {
            return Ok(Some(key));
        }
    }
    next(None)
}

/// The release at `key`, which waits on the queue, as the files it waits for:
/// `None` when it can no longer be identified, and a damaged row when the scan
/// holds it with other files, since each write of them moves the wait
/// ([`follow_scan_on`]).
fn waiting_candidate_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
) -> Result<Option<FolderCandidate>, DbError> {
    let Some(entry) = crate::release_groupings::load_candidate_entry_on(sql, key)?
        .filter(crate::CandidateEntry::identifiable)
    else {
        return Ok(None);
    };
    let waiting = super::load_standing_on(sql, key)?.identification.map(|waiting| waiting.files);
    if waiting != Some(CandidateFiles::of(&entry.candidate)) {
        return Err(DbError::unreadable(
            format!("the files {key} is queued to be identified as"),
            waiting,
        ));
    }
    Ok(Some(entry.candidate))
}

/// An identification that a cancel ended, and the run it had.
#[derive(Debug, Clone)]
pub struct CancelledIdentification {
    pub key: CandidateKey,
    pub run: Option<IdentifyRunId>,
}

// Each candidate being identified.
coven::read!(
    CandidatesInFlight { candidate_key: CandidateKey },
    r#"
    SELECT standing.candidate_key
    FROM import_candidate_standing AS standing
    WHERE standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
"#
);

// Each candidate whose run has not answered.
coven::read!(
    RunsUnanswered { candidate_key: CandidateKey },
    r#"
    SELECT standing.candidate_key
    FROM import_candidate_standing AS standing
    WHERE standing.identification IN ('queued', 'running') AND standing.identify_run IS NOT NULL
    ORDER BY standing.identify_run
"#
);

/// Cancel, inside the caller's write, the identification of each of `keys`
/// and of each copy being identified with it.
fn cancel_on(
    sql: &WriteContext<'_>,
    keys: Vec<CandidateKey>,
) -> Result<Vec<CancelledIdentification>, DbError> {
    let mut cancelled = Vec::new();
    for key in keys {
        // What the key's runs published, which a library release's has with no
        // standing.
        super::run_rows::delete_runs_of_key_on(sql, &key)?;
        let Some(held) = super::load_standing_on(sql, &key)?
            .identification
            .filter(|held| held.stage.in_flight())
        else {
            continue;
        };
        // A pick that the cancelled run or an earlier one stored imports
        // nothing by the fetch of its cover.
        super::pick_cover_rows::hold_pick_cover_import(sql, &held.files.content_hash)?;
        for copy in copies_in_flight_on(sql, &held.files)? {
            let moved = change_own_identification_on(sql, &copy, &IdentificationChange::Cancelled)?;
            let run = moved.before.and_then(|before| before.stage.run());
            cancelled.push(CancelledIdentification { key: copy, run });
        }
    }
    Ok(cancelled)
}

/// A candidate being identified: the files it is identified as, and its run,
/// `None` while it waits for one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateBeingIdentified {
    pub key: CandidateKey,
    pub files: CandidateFiles,
    pub run: Option<IdentifyRunId>,
}

// Each of the candidates at `keys` that is being identified.
coven::read!(
    InFlightOfKeys(keys: String) { key: CandidateKey },
    r#"
    SELECT standing.standing_key AS key, standing.*
    FROM @crate::import_state::fragments::Standing(
        keys: (SELECT unhex(asked.value) AS candidate_key FROM json_each(:keys) AS asked))
        AS standing
    WHERE standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
"#
);

impl CandidateBeingIdentified {
    fn of(row: InFlightOfKeysRow) -> Result<Self, DbError> {
        let InFlightOfKeysRow { key, standing } = row;
        let standing = super::standing_rows::standing_of(Some(standing), &key)?;
        let Some(StoredIdentification { files, stage }) = standing.identification else {
            panic!("{key}, read as being identified, has no identification");
        };
        Ok(Self { key, files, run: stage.run() })
    }
}

// The stored answers that are owed a check while their files are being
// identified, whose run decides the answer in place of the check.
coven::read!(
    ChecksReplaced { content_hash: String },
    r#"
    SELECT owed.content_hash
    FROM import_candidate_picture_check AS owed
    WHERE EXISTS (
        SELECT 1 FROM import_candidate_standing AS standing
        WHERE standing.content_hash = owed.content_hash
            AND standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick'))
"#
);

// The candidates on the queue, in its order.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    Queue { candidate_key: CandidateKey, admission: Option<String> },
    r#"
    SELECT queued.candidate_key, queued.admission
    FROM import_candidate_standing AS queued
    WHERE queued.identification = 'queued'
    ORDER BY queued.queue_place > 0, queued.admission DESC, queued.queue_place
"#
);

impl ImportTables {
    /// A person asked to identify the release at `key` now: it goes on the
    /// queue as a request, over whatever its identification was, and each
    /// copy being identified goes with it. Refused when the release may not be
    /// worked on, this device imported its files, or an import claims it.
    /// Returns the keys it queued: none, writing nothing, for a release that
    /// is set aside, which stores no answer.
    pub async fn ask_identification(
        &self,
        key: &CandidateKey,
    ) -> Result<Vec<CandidateKey>, bae_import_base::ImportError> {
        let key = key.clone();
        self.store.write(move |sql| ask_on(&sql, &key)).await
    }

    /// Put each candidate whose run has not answered on the queue again, as a
    /// person's request: what its run asks has changed since it started.
    /// Returns the keys it queued.
    pub async fn ask_running_identifications_again(&self) -> Result<Vec<CandidateKey>, DbError> {
        self.store
            .call(move |sql| {
                let mut queued = Vec::new();
                for row in statement_rows(sql, &RunsUnansweredParams {})? {
                    let key = row.candidate_key;
                    let Some(held) = super::load_standing_on(sql, &key)?.identification else {
                        panic!("{key}, whose run has not answered, is not being identified");
                    };
                    queued.extend(request_on(sql, &key, &held.files)?);
                }
                Ok(queued)
            })
            .await
    }

    /// Take the next candidate off the queue for `run`: the one of `shown`,
    /// which the person has open, else the first in the queue's order. Its row
    /// names the run from then on. `None` when nothing waits. A candidate that
    /// can no longer be identified as the files it waits for, as the release
    /// of a grouping that is blocked cannot, leaves the queue, and one whose
    /// stored rows are damaged leaves it as failed, in this write.
    pub async fn take_next_identification(
        &self,
        run: IdentifyRunId,
        shown: Vec<CandidateKey>,
    ) -> Result<Option<NextIdentification>, DbError> {
        self.store
            .call(move |sql| {
                while let Some(key) = next_waiting_on(sql, &shown)? {
                    let candidate = match waiting_candidate_on(sql, &key) {
                        Ok(Some(candidate)) => candidate,
                        Ok(None) => {
                            let withdraw = IdentificationChange::Withdraw;
                            change_own_identification_on(sql, &key, &withdraw)?;
                            continue;
                        }
                        Err(error) if error.database_failure() == DatabaseFailure::Damaged => {
                            let cause = bae_util::error_text::CauseChain(&error).to_string();
                            let failure = SaveFailure::NotWritten { error: cause };
                            let failed = IdentificationChange::WaitFailed { failure };
                            change_own_identification_on(sql, &key, &failed)?;
                            return Ok(Some(NextIdentification::Damaged { key, error }));
                        }
                        Err(error) => return Err(error),
                    };
                    let taken = IdentificationChange::Taken { run };
                    let Some(StoredIdentification {
                        files,
                        stage: IdentificationStage::Queued { admission, .. },
                    }) = change_own_identification_on(sql, &key, &taken)?.after
                    else {
                        panic!("{key}, taken as it waited, does not wait");
                    };
                    let taken = TakenIdentification { candidate, files, admission };
                    return Ok(Some(NextIdentification::Taken(taken)));
                }
                Ok(None)
            })
            .await
    }

    /// Cancel the identification of each of `keys`, whatever it is doing, and
    /// of each copy with it, and delete what the runs of `keys` published, a
    /// library release's included, in one write.
    pub async fn cancel_identifications(
        &self,
        keys: Vec<CandidateKey>,
    ) -> Result<Vec<CancelledIdentification>, DbError> {
        self.store.call(move |sql| cancel_on(sql, keys)).await
    }

    /// [`Self::cancel_identifications`] for each candidate being identified.
    pub async fn cancel_every_identification(
        &self,
    ) -> Result<Vec<CancelledIdentification>, DbError> {
        self.store
            .call(move |sql| {
                let keys = statement_rows(sql, &CandidatesInFlightParams {})?;
                cancel_on(sql, keys.into_iter().map(|row| row.candidate_key).collect())
            })
            .await
    }

    /// The identification in flight of each of `keys` that has one.
    pub async fn identifications_in_flight(
        &self,
        keys: impl IntoIterator<Item = &CandidateKey>,
    ) -> Result<Vec<CandidateBeingIdentified>, DbError> {
        let request = InFlightOfKeysParams { keys: crate::key_hex_list(keys.into_iter()) };
        let in_flight = self.store.read_rows(request).await?;
        in_flight.into_iter().map(CandidateBeingIdentified::of).collect()
    }

    /// Whether a candidate with the files `files` is being identified.
    pub async fn files_being_identified(&self, files: &CandidateFiles) -> Result<bool, DbError> {
        let files = files.clone();
        self.store.read(move |sql| Ok(!copies_in_flight_on(&sql, &files)?.is_empty())).await
    }

    /// The content hashes of the stored answers that are owed a check and
    /// whose files are being identified.
    pub async fn picture_checks_replaced(&self) -> Result<Vec<String>, DbError> {
        let replaced = self.store.read_rows(ChecksReplacedParams {}).await?;
        Ok(replaced.into_iter().map(|owed| owed.content_hash).collect())
    }

    /// The candidates on the queue, in its order, each with the admission that
    /// put it there, for a test.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn queue_for_test(&self) -> Result<Vec<(CandidateKey, Admission)>, DbError> {
        let queued = self.store.read_rows(QueueParams {}).await?;
        queued
            .into_iter()
            .map(|row| {
                let admission = row.admission.expect("the table checks a queued row's admission");
                Ok((row.candidate_key, super::standing_rows::admission_of(&admission)?))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "queue_rows_tests.rs"]
mod tests;
