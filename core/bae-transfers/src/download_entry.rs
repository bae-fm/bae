//! A release's entry in this device's download queue, as every reader of it
//! shows it: what it does and where it stands.

use crate::queued_releases::rows::entry_phase;
use crate::release_queue::ReleaseQueueState;
use bae_diagnostics::UiError;
use bae_store::DbError;
use bae_types::release_storage::ReleaseStorageAction;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

/// What a release's entry in the download queue does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadKind {
    /// Keeps the release's files whole on this device.
    Pin,
    /// Downloads the release's files into the person's folder and makes the
    /// release local.
    MoveToThisDevice,
}

impl DownloadKind {
    /// The kind's name in the download queue's and its batch's `kind` columns:
    /// its release storage action's.
    pub fn key(self) -> &'static str {
        match self {
            Self::Pin => ReleaseStorageAction::Pin,
            Self::MoveToThisDevice => ReleaseStorageAction::MoveToThisDevice,
        }
        .key()
    }
}

impl FromSql for DownloadKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let name = value.as_str()?;
        [Self::Pin, Self::MoveToThisDevice].into_iter().find(|kind| kind.key() == name).ok_or_else(
            || FromSqlError::Other(format!("download kind {name} names no kind").into()),
        )
    }
}

/// A release's entry in the download queue: what it does, and where it
/// stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadEntry {
    pub kind: DownloadKind,
    pub step: DownloadStep,
}

/// Where a release's entry in the download queue stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadStep {
    /// Waiting its turn.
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

/// Where an entry of the download queue stands, as its row stores it, and where
/// the library is.
#[derive(Debug)]
pub struct StoredDownloadStep {
    pub state: String,
    pub category: Option<String>,
    pub error: Option<String>,
    pub original_problem: Option<String>,
    pub original_file: Option<String>,
    pub storage_location: Option<coven::StorageConfig>,
}

impl DownloadStep {
    /// Where the entry of `release_id` stands; an error for columns that no
    /// writer stores together.
    pub fn stored(release_id: &str, stored: StoredDownloadStep) -> Result<Self, DbError> {
        let StoredDownloadStep {
            state,
            category,
            error,
            original_problem,
            original_file,
            storage_location,
        } = stored;
        if state != "waiting" {
            return Ok(match entry_phase(release_id, &state, category, error)? {
                ReleaseQueueState::Queued => Self::Queued,
                ReleaseQueueState::Active { progress: () } => Self::Running,
                ReleaseQueueState::Failed { error } => Self::Failed { error },
            });
        }
        let column = format!("the original that the pin of release {release_id} waits for");
        let (Some(problem), Some(file_name), Some(location)) =
            (original_problem, original_file, storage_location)
        else {
            return Err(DbError::unreadable(column, None::<String>));
        };
        Ok(Self::Waiting(AwaitedOriginal {
            file_name,
            problem: bae_store::original_problem::named(&column, &problem)?,
            computer: bae_store::network::keeping_computer_name(&location)?.to_owned(),
        }))
    }
}

// Each release's entry in the download queue, by the release.
coven::fragment!(
    QueuedDownloadEntry complete { storage_location: Option<coven::StorageConfig> },
    r#"
    SELECT queued.release_id, queued.kind, queued.state, queued.category, queued.error,
           queued.original_problem, queued.original_file,
           CASE WHEN queued.state = 'waiting'
                THEN (SELECT status.location FROM coven_sync_status AS status)
           END AS storage_location
    FROM download_queue AS queued
"#
);

impl QueuedDownloadEntry {
    /// The entry; an error for a state no entry has.
    pub fn entry(&self) -> Result<DownloadEntry, DbError> {
        let kind = [DownloadKind::Pin, DownloadKind::MoveToThisDevice]
            .into_iter()
            .find(|kind| kind.key() == self.kind)
            .ok_or_else(|| DbError::unreadable("a download's kind", &self.kind))?;
        let step = DownloadStep::stored(
            &self.release_id,
            StoredDownloadStep {
                state: self.state.clone(),
                category: self.category.clone(),
                error: self.error.clone(),
                original_problem: self.original_problem.clone(),
                original_file: self.original_file.clone(),
                storage_location: self.storage_location.clone(),
            },
        )?;
        Ok(DownloadEntry { kind, step })
    }
}
