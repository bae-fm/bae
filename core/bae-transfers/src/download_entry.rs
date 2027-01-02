//! A release's download, as every reader of it shows it: what it does and
//! where it stands. Each download is coven's, named by the release's id
//! (`coven_downloads`), and nothing of it is in a table of bae's.

use bae_diagnostics::UiError;
use bae_store::DbError;
use coven::DownloadKind;

/// A release's download: what it does, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadEntry {
    pub kind: DownloadKind,
    pub step: DownloadStep,
}

/// Where a release's download stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadStep {
    /// Waiting its turn, or for what holds the queue.
    Queued,
    /// Downloading.
    Running,
    /// Waiting for an original that the computer that keeps the library can't
    /// read, until that computer can or the person cancels it.
    Waiting(AwaitedOriginal),
    /// Stopped by its error, until retried.
    Failed { error: UiError },
}

/// The original a pin waits for: a file of the release that the computer that
/// keeps the library can't read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwaitedOriginal {
    /// The file's name.
    pub file_name: String,
    pub problem: coven::OriginalProblem,
    /// The name of the computer that keeps the library.
    pub computer: String,
}

/// Where a download that is queued or runs stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingDownloadStep {
    /// Waiting its turn.
    Queued,
    /// Downloading.
    Running,
}

// Each release's download, by the release. `running` says whether coven runs it
// now, and `state` what its last try left, as `coven_downloads` names it. A
// download that failed or waits for an original has coven's record of why, and
// one that waits for an original the name of the file and where the library is.
// `cause` is the error behind the record of a failed one, while the process
// that met it runs. Each column past the third is a lookup of one download by
// its name, so a read of one release's reads no other download.
coven::fragment!(
    QueuedDownloadEntry complete {
        kind: DownloadKind,
        running: bool,
        record: Option<coven::PendingRecord>,
        cause: Option<String>,
        original_file: Option<String>,
        storage_location: Option<coven::StorageConfig>,
    },
    r#"
    SELECT asked.name AS release_id, asked.kind, asked.state,
           EXISTS (SELECT 1 FROM coven_running_download AS active
                   WHERE active.name = asked.name) AS running,
           CASE WHEN asked.state IN ('failed', 'original_unavailable')
                THEN (SELECT met.record FROM coven_pending AS met
                      WHERE met.position = (SELECT phases.pending
                                            FROM coven_download_phases AS phases
                                            WHERE phases.name = asked.name)
                      LIMIT 1)
           END AS record,
           CASE WHEN asked.state = 'failed'
                THEN (SELECT met.cause FROM coven_pending AS met
                      WHERE met.position = (SELECT phases.pending
                                            FROM coven_download_phases AS phases
                                            WHERE phases.name = asked.name)
                      LIMIT 1)
           END AS cause,
           CASE WHEN asked.state = 'original_unavailable'
                THEN (SELECT stored.original_filename
                      FROM @bae_records::records::spread_fragments::ReleaseFileRow AS stored
                      WHERE stored.stored_file = asked.file LIMIT 1)
           END AS original_file,
           CASE WHEN asked.state = 'original_unavailable'
                THEN (SELECT status.location FROM coven_sync_status AS status)
           END AS storage_location
    FROM coven_downloads AS asked
"#
);

impl QueuedDownloadEntry {
    /// The download; an error for columns that coven stores together nowhere.
    /// One that waits for an original of a release that the library no longer
    /// has shows as queued: no file of it has a name to show.
    pub fn entry(&self) -> Result<DownloadEntry, DbError> {
        let unreadable = |problem: String| {
            DbError::unreadable(format!("the download of release {}", self.release_id), problem)
        };
        let step = match (self.state.as_str(), &self.record) {
            _ if self.running => DownloadStep::Running,
            ("queued" | "retrying", _) => DownloadStep::Queued,
            ("failed", Some(record)) => DownloadStep::Failed {
                error: bae_diagnostics::download_failure(record, self.cause.as_deref()),
            },
            ("original_unavailable", Some(record)) => {
                let coven::PendingReason::FileUnavailable(coven::FileMissingReason::Original(
                    problem,
                )) = &record.reason
                else {
                    return Err(unreadable(format!("waits for an original with {record}")));
                };
                match (&self.original_file, &self.storage_location) {
                    (Some(file_name), Some(location)) => DownloadStep::Waiting(AwaitedOriginal {
                        file_name: file_name.clone(),
                        problem: *problem,
                        computer: bae_store::network::keeping_computer_name(location)?.to_owned(),
                    }),
                    (None, _) => DownloadStep::Queued,
                    (Some(_), None) => {
                        return Err(unreadable("no storage to name the computer of".into()));
                    }
                }
            }
            (state, record) => {
                return Err(unreadable(format!("state {state} with the record {record:?}")));
            }
        };
        Ok(DownloadEntry { kind: self.kind, step })
    }
}
