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

use super::picture_check_rows::{load_picture_check_on, PictureCheck};
use super::*;
use bae_import_base::candidate_standing::{IdentificationChange, SaveFailure};
use bae_import_base::folder_scanner::FolderCandidate;
use bae_import_base::CandidateFiles;
use bae_store::database_failure::{DatabaseFailure, FailedDatabaseCall as _};
use bae_store::{statement_optional, statement_rows};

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

/// The watched folder of a check's candidate as the check's row was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedBefore {
    watched_folder_path: std::path::PathBuf,
    /// The generation of its last scan, when that had read the folder whole.
    ended_scan: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct DamagedCheck {
    pub check_id: String,
    pub content_hash: String,
    pub key: CandidateKey,
    pub files: Option<CandidateFiles>,
}

// The keys a scan holds the files of a waiting check at, of those in `keys`, or
// of all for `NULL`, but for the checks in `started`: the answers that picked a
// release first for `picked_first`, and else the others first, each in the order
// their checks were first owed. `CROSS JOIN` reads the owed checks first, not
// every candidate the scans hold.
coven::read!(
    WaitingChecks(started: String, keys: Option<String>, picked_first: bool) {
        content_hash: String,
        check_id: String,
        candidate_key: CandidateKey,
    },
    r#"
    SELECT owed.content_hash, owed.check_id, scan.candidate_key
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
                AND (standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
                    OR (owed.stopped = 'failed'
                        AND standing.identification IN ('not_written', 'inapplicable'))))
    ORDER BY (owed.covers IS NOT NULL) <> :picked_first, owed.rowid, scan.candidate_key
"#
);

coven::read!(
    StartedCheckOwed(content_hash: String, check_id: String) { identifying: bool },
    r#"
    SELECT EXISTS (
        SELECT 1 FROM import_candidate_standing AS standing
        WHERE standing.content_hash = owed.content_hash
            AND standing.identification IN ('queued', 'running', 'finalizing', 'reading_pick')
    ) AS identifying
    FROM import_candidate_picture_check AS owed
    WHERE owed.content_hash = :content_hash AND owed.check_id = :check_id
"#
);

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

/// The first of `rows` whose candidate may still be identified, as its files.
fn first_answerable_on(
    sql: &impl bae_store::ReadStatements,
    rows: Vec<WaitingChecksRow>,
) -> Result<Option<NextCheck>, DbError> {
    for WaitingChecksRow { content_hash, check_id, candidate_key } in rows {
        let damaged = |files| DamagedCheck {
            check_id: check_id.clone(),
            content_hash: content_hash.clone(),
            key: candidate_key.clone(),
            files,
        };
        let entry = match crate::release_groupings::load_candidate_entry_on(sql, &candidate_key) {
            Ok(entry) => entry,
            Err(error) if error.database_failure() == DatabaseFailure::Damaged => {
                return Ok(Some(NextCheck::Damaged { check: damaged(None), error }));
            }
            Err(error) => return Err(error),
        };
        let Some(entry) = entry.filter(crate::CandidateEntry::identifiable) else {
            continue;
        };
        let candidate = entry.candidate;
        match load_picture_check_on(sql, &content_hash) {
            Ok(Some(check)) => {
                let watched_folder_path = candidate.watched_folder_path.clone();
                let ended_scan =
                    crate::folder_scans::roots::ended_scan_on(sql, &watched_folder_path)?;
                let scanned = ScannedBefore { watched_folder_path, ended_scan };
                let waiting = WaitingCheck { candidate, check, scanned };
                return Ok(Some(NextCheck::Waiting(Box::new(waiting))));
            }
            Ok(None) => {}
            Err(error) if error.database_failure() == DatabaseFailure::Damaged => {
                let files = Some(CandidateFiles::of(&candidate));
                return Ok(Some(NextCheck::Damaged { check: damaged(files), error }));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(None)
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
                        WaitingChecksParams { started: started.clone(), keys, picked_first };
                    first_answerable_on(&sql, statement_rows(&sql, &request)?)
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
        self.store
            .read(move |sql| {
                started
                    .iter()
                    .map(|check| {
                        let request = StartedCheckOwedParams {
                            content_hash: check.files.content_hash.clone(),
                            check_id: check.check_id.clone(),
                        };
                        let Some(owed) = statement_optional(&sql, &request)? else {
                            return Ok(StartedCheckNow::Gone);
                        };
                        let entry =
                            crate::release_groupings::load_candidate_entry_on(&sql, &check.key);
                        // The next look for a check reports a damaged candidate.
                        let entry = match entry {
                            Err(error) if error.database_failure() == DatabaseFailure::Damaged => {
                                None
                            }
                            entry => entry?,
                        };
                        let held = entry.is_some_and(|entry| {
                            entry.identifiable()
                                && CandidateFiles::of(&entry.candidate) == check.files
                        });
                        Ok(match held && !owed.identifying {
                            true => StartedCheckNow::Owed,
                            false => StartedCheckNow::Displaced,
                        })
                    })
                    .collect()
            })
            .await
    }

    /// Record that the check `check_id` of the files `content_hash` could not
    /// reach its folder: it waits for the end of a scan. Nothing is written once
    /// it is owed no more, nor when a scan of the folder has ended since the
    /// check started, as `scanned` tells: the check then goes on waiting to start.
    pub async fn leave_check_for_a_scan(
        &self,
        content_hash: &str,
        check_id: &str,
        scanned: Option<ScannedBefore>,
    ) -> Result<(), DbError> {
        let (content_hash, check_id) = (content_hash.to_string(), check_id.to_string());
        self.store
            .call(move |sql| {
                if let Some(ScannedBefore { watched_folder_path, ended_scan }) = &scanned {
                    let now = crate::folder_scans::roots::ended_scan_on(sql, watched_folder_path)?;
                    if now.is_some() && now != *ended_scan {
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
