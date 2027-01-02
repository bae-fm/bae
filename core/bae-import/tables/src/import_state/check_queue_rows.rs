//! The queue of the checks that stored answers are owed against their folders'
//! pictures: the rows of `import_candidate_picture_check`, which are its tasks
//! and the only place they are kept.
//!
//! The write that stores an answer reached without the pictures writes its row,
//! and the check's write or a person's decision deletes it. A row waits while
//! none of its files is being identified, since the identification decides their
//! answer, and while nothing stopped its check: a check that could not reach its
//! folder waits for the end of a scan, and one that bae failed for the person's
//! *Retry* of the failure its candidate shows. The identification queue's loop
//! keeps in memory the checks that run, which it names as it asks for the next.

use super::picture_check_rows::{picture_check_of, PictureCheck};
use super::*;
use crate::release_groupings::fragments::EnteredCandidate;
use bae_import_base::candidate_standing::{IdentificationChange, SaveFailure};
use bae_import_base::folder_scanner::FolderCandidate;
use bae_import_base::CandidateFiles;
use bae_store::database_failure::{DatabaseFailure, FailedDatabaseCall as _};
use bae_store::statement_optional;

/// A check that the loop has started: the check `check_id` of `files` at `key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedCheck {
    pub check_id: String,
    pub key: CandidateKey,
    pub files: CandidateFiles,
}

/// What a started check's row says of it now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartedCheckNow {
    /// The check is still owed, of the same files at the same key.
    Owed,
    /// The check is still owed, and this run of it is over: its files are being
    /// identified, or they are no longer the ones at its key.
    Displaced,
    /// The row is gone, or names another check.
    Gone,
}

/// What the loop found when it looked for the next check to start.
#[derive(Debug)]
pub enum NextCheck {
    /// The check of `candidate`'s stored answer waits.
    Waiting(Box<WaitingCheck>),
    /// What the library stores of the check, or of its candidate at `key`, is
    /// damaged, as `error` says. `files` is `None` when the candidate's own row
    /// can't be read.
    Damaged { check: DamagedCheck, error: DbError },
}

#[derive(Debug, Clone)]
pub struct WaitingCheck {
    pub candidate: FolderCandidate,
    pub check: PictureCheck,
    pub scanned: ScannedBefore,
}

/// How many scans had ended having read their watched folder whole when a check
/// was read to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScannedBefore(i64);

#[derive(Debug, Clone)]
pub struct DamagedCheck {
    pub check_id: String,
    pub content_hash: String,
    pub key: CandidateKey,
    pub files: Option<CandidateFiles>,
}

// The next check to start, with the release to check and how many whole scans
// have ended: the first waiting check of a release that may be identified, of
// those the scans hold at `keys`, or at any key for `NULL`, but for the checks in
// `started`. The answers that picked a release go first for `picked_first`, and
// else the others do, each in the order their checks were first owed. `CROSS
// JOIN` reads the owed checks first, not every candidate the scans hold.
coven::read!(
    NextWaitingCheck(started: String, keys: Option<String>, picked_first: bool) {
        content_hash: String,
        entries: i64,
    },
    r#"
    WITH waiting AS MATERIALIZED (
        SELECT owed.content_hash, scan.candidate_key
        FROM import_candidate_picture_check AS owed
        CROSS JOIN @crate::folder_scans::row_fragments::ScanContent AS scan
            ON scan.content_hash = owed.content_hash
        WHERE owed.check_id NOT IN (SELECT started.value FROM json_each(:started) AS started)
            AND (:keys IS NULL OR scan.candidate_key IN (
                SELECT unhex(asked.value) FROM json_each(:keys) AS asked))
            AND owed.stopped IS NOT 'unreached'
            AND NOT EXISTS (
                SELECT 1 FROM import_candidate_standing AS standing
                WHERE standing.content_hash = owed.content_hash
                    AND (standing.identification IN
                            ('queued', 'running', 'finalizing', 'reading_pick')
                        OR (owed.stopped = 'failed'
                            AND standing.identification IN ('not_written', 'inapplicable'))))
            AND EXISTS (
                SELECT 1
                FROM @crate::release_groupings::fragments::IdentifiableCandidates(
                    keys: (SELECT scan.candidate_key AS candidate_key)) AS identifiable)
        ORDER BY (owed.covers IS NOT NULL) <> :picked_first, owed.rowid, scan.candidate_key
        LIMIT 1
    )
    SELECT waiting.content_hash, COUNT(*) AS entries, entry.*, owed.*, scans.*
    FROM waiting
    CROSS JOIN @crate::release_groupings::fragments::EnteredCandidate(
        keys: (SELECT waiting.candidate_key FROM waiting)) AS entry
    CROSS JOIN @crate::import_state::picture_check_rows::StoredPictureCheck(
        files: (SELECT waiting.content_hash FROM waiting)) AS owed
    LEFT JOIN @crate::folder_scans::row_fragments::WholeScans AS scans ON 1
    GROUP BY waiting.candidate_key
"#
);

// What the rows say of each check in `started`, a JSON array of `StartedCheckKey`,
// in its order: whether the check is still owed, whether anything identifies its
// files, and the entry that the scan holds at its key, with how many it holds
// there.
coven::read!(
    StartedChecksOwed(started: String) { owed: bool, identifying: bool, entries: i64 },
    r#"
    SELECT owed.check_id IS NOT NULL AS owed,
        EXISTS (
            SELECT 1 FROM import_candidate_standing AS standing
            WHERE standing.content_hash = owed.content_hash
                AND standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
        ) AS identifying,
        COUNT(*) AS entries,
        entry.*
    FROM json_each(:started) AS started
    LEFT JOIN import_candidate_picture_check AS owed
        ON owed.content_hash = started.value ->> 'content_hash'
        AND owed.check_id = started.value ->> 'check_id'
    LEFT JOIN @crate::release_groupings::fragments::EnteredCandidate(
        keys: (SELECT DISTINCT unhex(named.value ->> 'key') AS candidate_key
               FROM json_each(:started) AS named)) AS entry
        ON entry.path = unhex(started.value ->> 'key')
    GROUP BY started.key
    ORDER BY started.key
"#
);

/// A started check as `StartedChecksOwed` names it.
#[derive(serde::Serialize)]
struct StartedCheckKey<'a> {
    check_id: &'a str,
    /// The candidate's key in hex.
    key: String,
    content_hash: &'a str,
}

impl<'a> StartedCheckKey<'a> {
    fn of(StartedCheck { check_id, key, files }: &'a StartedCheck) -> Self {
        Self { check_id, key: hex::encode(key.as_bytes()), content_hash: &files.content_hash }
    }
}

impl StartedChecksOwedRow {
    /// What the row says of the started check of `files`.
    fn now(self, files: &CandidateFiles) -> Result<StartedCheckNow, DbError> {
        if !self.owed {
            return Ok(StartedCheckNow::Gone);
        }
        // A key with more than one entry is damaged.
        let entry = self.entry.filter(|_| self.entries == 1);
        let entry = entry.map(|EnteredCandidate { scan, grouping, standing, imported }| {
            crate::CandidateEntry::of(scan, grouping, standing, imported)
        });
        let entry = match entry.transpose() {
            // The next look for a check reports a damaged candidate.
            Err(error) if error.database_failure() == DatabaseFailure::Damaged => None,
            entry => entry?.flatten(),
        };
        let held = entry.is_some_and(|entry| {
            entry.identifiable() && CandidateFiles::of(&entry.candidate) == *files
        });
        Ok(match held && !self.identifying {
            true => StartedCheckNow::Owed,
            false => StartedCheckNow::Displaced,
        })
    }
}

coven::write!(
    StopCheck(content_hash: &'p str, check_id: &'p str, stopped: &'static str),
    r#"
    UPDATE import_candidate_picture_check SET stopped = :stopped
    WHERE content_hash = :content_hash AND check_id = :check_id
"#
);

coven::write!(
    RetryUnreachedChecks,
    r#"
    UPDATE import_candidate_picture_check SET stopped = NULL WHERE stopped = 'unreached'
"#
);

coven::write!(
    RetryFailedCheck(content_hash: &'p str),
    r#"
    UPDATE import_candidate_picture_check SET stopped = NULL
    WHERE content_hash = :content_hash AND stopped = 'failed'
"#
);

/// Have each check that could not reach its folder wait again, inside the write
/// of a scan's end and as the library opens.
pub(crate) fn retry_unreached_checks_on(sql: &WriteContext<'_>) -> Result<(), DbError> {
    sql.run(&RetryUnreachedChecksParams {})?;
    Ok(())
}

/// Have the failed check of the files `content_hash` wait again, inside the
/// write that queues an identification of them: where that one stores no
/// answer, the check goes on.
pub(super) fn retry_failed_check_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&RetryFailedCheckParams { content_hash })?;
    Ok(())
}

impl NextWaitingCheckRow {
    /// The check that the row is of, or what of it can't be read.
    fn next_check(self) -> Result<NextCheck, DbError> {
        let Self { content_hash, entries, entry, owed, scans } = self;
        let Some(scans) = scans else {
            return Err(DbError::unreadable("folder_scan_generation_sequence", "no row"));
        };
        let (check_id, key) = (owed.check_id.clone(), entry.scan.path.clone());
        let damaged = |files, error: DbError| match error.database_failure() {
            DatabaseFailure::Damaged => {
                let check = DamagedCheck { check_id, content_hash, key, files };
                Ok(NextCheck::Damaged { check, error })
            }
            _ => Err(error),
        };
        if entries != 1 {
            let what = format!("the releases stored at {}", entry.scan.path);
            return damaged(None, DbError::unreadable(what, entries));
        }
        let candidate = match crate::release_groupings::release_entry_of(entry) {
            Ok(entry) => entry.candidate,
            Err(error) => return damaged(None, error),
        };
        match picture_check_of(owed) {
            Ok(check) => {
                let scanned = ScannedBefore(scans.whole_scans_ended);
                Ok(NextCheck::Waiting(Box::new(WaitingCheck { candidate, check, scanned })))
            }
            Err(error) => damaged(Some(CandidateFiles::of(&candidate)), error),
        }
    }
}

impl ImportTables {
    /// The next check to start, but for the checks `started`: one of a folder
    /// that `shown` holds, else, unless `picked_first` is `None`, the first of
    /// the rest. `picked_first` says whether the answers that picked a release
    /// go ahead of the others.
    pub async fn next_picture_check(
        &self,
        shown: Vec<CandidateKey>,
        started: Vec<String>,
        picked_first: Option<bool>,
    ) -> Result<Option<NextCheck>, DbError> {
        let started = serde_json::to_string(&started)
            .map_err(|error| DbError::encode("the started checks", error))?;
        self.store
            .read(move |sql| {
                let waiting = |keys: Option<String>, picked_first: bool| {
                    let request =
                        NextWaitingCheckParams { started: started.clone(), keys, picked_first };
                    let next = statement_optional(&sql, &request)?;
                    next.map(NextWaitingCheckRow::next_check).transpose()
                };
                if !shown.is_empty() {
                    let keys = crate::key_hex_list(shown.iter());
                    if let Some(next) = waiting(Some(keys), true)? {
                        return Ok(Some(next));
                    }
                }
                match picked_first {
                    Some(picked_first) => waiting(None, picked_first),
                    None => Ok(None),
                }
            })
            .await
    }

    /// What the rows say of each of `started`, in their order.
    pub async fn started_picture_checks(
        &self,
        started: Vec<StartedCheck>,
    ) -> Result<Vec<StartedCheckNow>, DbError> {
        let keys: Vec<_> = started.iter().map(StartedCheckKey::of).collect();
        let keys = serde_json::to_string(&keys)
            .map_err(|error| DbError::encode("the started checks", error))?;
        let rows = self.store.read_rows(StartedChecksOwedParams { started: keys }).await?;
        rows.into_iter().zip(&started).map(|(row, check)| row.now(&check.files)).collect()
    }

    /// Record that the check `check_id` of the files `content_hash` could not
    /// reach its folder: it waits for the end of a scan. Nothing is written once
    /// it is owed no more, nor when a scan that read a watched folder whole has
    /// ended since the check was read, as `scanned` tells: the check then goes on
    /// waiting to start.
    pub async fn leave_check_for_a_scan(
        &self,
        content_hash: &str,
        check_id: &str,
        scanned: Option<ScannedBefore>,
    ) -> Result<(), DbError> {
        let (content_hash, check_id) = (content_hash.to_string(), check_id.to_string());
        self.store
            .call(move |sql| {
                if let Some(ScannedBefore(before)) = scanned {
                    if crate::folder_scans::roots::whole_scans_ended_on(sql)? != before {
                        return Ok(());
                    }
                }
                sql.run(&StopCheckParams {
                    content_hash: &content_hash,
                    check_id: &check_id,
                    stopped: "unreached",
                })?;
                Ok(())
            })
            .await
    }

    /// Record at `candidate_key` that bae failed the check `check_id` of the
    /// stored answer of `files` as their failed identification; the check waits
    /// for the person to retry that. Nothing is written once the check is owed no
    /// more.
    pub async fn fail_picture_check(
        &self,
        candidate_key: &CandidateKey,
        files: &CandidateFiles,
        check_id: &str,
        failure: SaveFailure,
    ) -> Result<(), DbError> {
        let (candidate_key, files) = (candidate_key.clone(), files.clone());
        let check_id = check_id.to_string();
        self.store
            .call(move |sql| {
                let stopped = sql.run(&StopCheckParams {
                    content_hash: &files.content_hash,
                    check_id: &check_id,
                    stopped: "failed",
                })?;
                if stopped == 1 {
                    super::change_identification_on(
                        sql,
                        &candidate_key,
                        &IdentificationChange::CheckFailed {
                            files: files.clone(),
                            failure: failure.clone(),
                        },
                    )?;
                }
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "check_queue_rows_tests.rs"]
mod tests;
