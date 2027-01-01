//! Why a transfer, an export or a save failed, and the class the person is
//! shown for it.

use bae_audio::sparse_buffer::SourceReadError;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_util::error_text::CauseChain;
use bae_util::task_failure::{Bug, TaskFailed};

/// What asked for a release that the library no longer holds: an export, a
/// save, or a transfer of its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferWork {
    Export,
    Save,
    Transfer,
}

/// A read or a write that a save failed at, with the error that says why.
#[derive(thiserror::Error, Debug)]
pub enum SaveIoError {
    /// Writing the saved file or its tags failed while `doing`. The tag
    /// library's errors name their cause only in their source, so the line
    /// prints the whole chain.
    #[error("{doing}: {}", CauseChain(error.as_ref()))]
    Write {
        doing: &'static str,
        #[source]
        error: Box<dyn std::error::Error + Send + Sync>,
    },
    /// A source's audio could not be read.
    #[error("source read failed: {0}")]
    SourceRead(#[source] SourceReadError),
}

impl TypedError for SaveIoError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, SaveIoError { Write, SourceRead }));
        match self {
            Self::Write { error, .. } => fields.cause(error.as_ref()),
            Self::SourceRead(error) => fields.cause(error.shared()),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum TransferError {
    #[error("Database error: {0}")]
    Database(#[from] bae_store::DbError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    /// A release an operation names is not in the library: it was deleted,
    /// here or on another device, before the operation read it. `work` is
    /// what asked for it, whose line the refusal shows under.
    #[error("release {release_id} is not in the library")]
    ReleaseMissing { release_id: String, work: TransferWork },
    /// A computer keeps the library, so `action` doesn't apply to its releases
    /// on this device. That computer has each release in one state, with
    /// nothing to upload, pin or unpin, and no device moves a release out of
    /// it, where the library's other devices read it. Nothing changed.
    #[error("a computer keeps this library, so bae can't {} this device", action_words(*.action))]
    KeptByAComputer { action: bae_types::release_storage::ReleaseStorageAction },
    /// The file name pattern a save names its files by can't make a name;
    /// nothing was written.
    #[error("the file name pattern can't make a name: {0}")]
    FilenamePattern(bae_preferences::NamePatternError),
    /// The folder name pattern a release save names its folder by can't make
    /// a name; nothing was written.
    #[error("the folder name pattern can't make a name: {0}")]
    FolderPattern(bae_preferences::NamePatternError),
    /// A verbatim release export (reproducing the imported file set) failed.
    #[error("Export error: {0}")]
    Export(String),
    /// A save (rendered output — track or release) failed.
    #[error("Save error: {0}")]
    Save(String),
    /// A save that a read or a write failed.
    #[error("Save error: {0}")]
    SaveIo(#[source] SaveIoError),
    /// A track's stored audio could not be read as a save reads it.
    #[error("Track mapping error: {0}")]
    TrackMapping(String),
    #[error("Storage error: {0}")]
    Storage(String),
    /// Reading, pinning, or unpinning a file's bytes through coven failed.
    #[error("{operation}: {error}")]
    FileRead {
        operation: String,
        #[source]
        error: Box<coven::FileReadError>,
    },
    /// A write moving a release's files to the cloud did not commit: no
    /// storage is set up, the release is gone or holds no files, coven
    /// refused to move one of its files, or the store failed.
    #[error(transparent)]
    StorageMove(crate::StorageMoveError),
    /// Downloading a release's files to this device failed, or the write
    /// that switches them did.
    #[error("make release local: {0}")]
    MoveToThisDevice(#[source] Box<coven::DeviceOnlyError>),
    /// The save settings a save records as last used could not be written.
    #[error(transparent)]
    Preferences(#[from] bae_preferences::PreferencesError),
    #[error(transparent)]
    Sync(#[from] coven::SyncError),
    /// The transfers closed before the work could start.
    #[error(transparent)]
    Closed(#[from] bae_diagnostics::TasksClosed),
    /// A bug: what the transfers read broke a guarantee of their own.
    #[error("{0}")]
    Internal(String),
    /// Work that panicked, which its owner reported.
    #[error(transparent)]
    Panicked(#[from] Bug),
    /// Work run apart from its caller gave no result: it panicked (a bug the
    /// caller has reported), or its runtime is shutting down under it.
    #[error(transparent)]
    Unfinished(#[from] TaskFailed),
    /// A request the transfers refuse as asked, such as an empty selection.
    #[error("{0}")]
    Validation(String),
}

impl TransferError {
    /// The refusal of `work` asked of `release_id`, which the library no
    /// longer holds.
    pub fn release_missing(release_id: &str, work: TransferWork) -> Self {
        Self::ReleaseMissing { release_id: release_id.to_string(), work }
    }

    pub(crate) fn file_read(operation: impl Into<String>, error: coven::FileReadError) -> Self {
        Self::FileRead { operation: operation.into(), error: Box::new(error) }
    }

    /// The class the person is shown.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::Preferences(error) => error.category(),
            Self::Validation(_) => C::Config,
            Self::Sync(error) => bae_diagnostics::sync_category(error),
            Self::ReleaseMissing { work, .. } => match work {
                TransferWork::Export => C::Export,
                TransferWork::Save => C::Save,
                // A transfer has no line of its own, so its refusal shows
                // the internal one.
                TransferWork::Transfer => C::Internal,
            },
            Self::KeptByAComputer { .. } => C::KeptByAComputer,
            Self::FilenamePattern(_) => C::FilenamePatternInvalid,
            Self::FolderPattern(_) => C::FolderPatternInvalid,
            Self::Export(_) => C::Export,
            Self::Save(_) | Self::SaveIo(_) => C::Save,
            Self::FileRead { error, .. } => bae_diagnostics::file_read_category(error),
            Self::MoveToThisDevice(error) => bae_diagnostics::device_only_category(error),
            Self::StorageMove(error) => storage_move_category(error),
            Self::Io(_)
            | Self::TrackMapping(_)
            | Self::Storage(_)
            | Self::Closed(_)
            | Self::Internal(_)
            | Self::Panicked(_)
            | Self::Unfinished(_) => C::Internal,
        }
    }
}

/// What `action` does between a library's releases and this device, as the
/// refusal of it says.
fn action_words(action: bae_types::release_storage::ReleaseStorageAction) -> &'static str {
    use bae_types::release_storage::ReleaseStorageAction as A;
    match action {
        A::Upload => "upload its releases from",
        A::Pin => "pin its releases on",
        A::Unpin => "unpin its releases on",
        A::MoveToThisDevice => "move its releases to",
    }
}

/// The class a refused move to the cloud is shown in: the store's own when
/// its write failed, and otherwise a bug, since the Storage Manager offers
/// the move only when it can run.
fn storage_move_category(error: &crate::StorageMoveError) -> bae_diagnostics::UiErrorCategory {
    use bae_store::WriteError as E;
    match error {
        E::Database(error) => bae_diagnostics::database_category(error),
        E::Refused(_) => bae_diagnostics::UiErrorCategory::Internal,
        E::Rollback { operation, .. } | E::FileCleanup { write: operation, .. } => {
            storage_move_category(operation)
        }
    }
}

/// A bug a coven call carried back, which its owner reported as it
/// returned, or a panic its owner reported; whoever meets the failure above
/// shows it and doesn't report it again.
impl bae_util::task_failure::ReportedBug for TransferError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::Io(error) => error.reported_bug(),
            Self::Preferences(error) => error.reported_bug(),
            Self::FileRead { error, .. } => error.reported_bug(),
            Self::MoveToThisDevice(error) => error.reported_bug(),
            Self::StorageMove(error) => error.reported_bug(),
            Self::Sync(error) => error.reported_bug(),
            Self::Panicked(bug) => Some(bug),
            _ => None,
        }
    }
}

impl TypedError for TransferError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            TransferError {
                Database,
                Io,
                ReleaseMissing,
                KeptByAComputer,
                FilenamePattern,
                FolderPattern,
                Export,
                Save,
                SaveIo,
                TrackMapping,
                Storage,
                FileRead,
                StorageMove,
                MoveToThisDevice,
                Preferences,
                Sync,
                Closed,
                Internal,
                Panicked,
                Unfinished,
                Validation
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Io(error) => error.record(fields),
            Self::FilenamePattern(error) | Self::FolderPattern(error) => error.record(fields),
            Self::SaveIo(error) => error.record(fields),
            Self::FileRead { error, .. } => error.record(fields),
            Self::StorageMove(error) => error.record(fields),
            Self::MoveToThisDevice(error) => error.record(fields),
            Self::Preferences(error) => error.record(fields),
            Self::Sync(error) => error.record(fields),
            Self::Closed(error) => error.record(fields),
            Self::Panicked(bug) => bug.record(fields),
            Self::Unfinished(failed) => failed.record(fields),
            Self::ReleaseMissing { .. }
            | Self::KeptByAComputer { .. }
            | Self::Export(_)
            | Self::Save(_)
            | Self::TrackMapping(_)
            | Self::Storage(_)
            | Self::Internal(_)
            | Self::Validation(_) => {}
        }
    }
}

/// Tracked work that never started because the transfers closed, or that
/// its runtime ended before it finished.
impl From<bae_diagnostics::TrackedRunError> for TransferError {
    fn from(error: bae_diagnostics::TrackedRunError) -> Self {
        match error {
            bae_diagnostics::TrackedRunError::Closed(closed) => Self::Closed(closed),
            bae_diagnostics::TrackedRunError::Unfinished(failed) => Self::Unfinished(failed),
        }
    }
}

impl From<coven::DbError> for TransferError {
    fn from(error: coven::DbError) -> Self {
        Self::Database(error.into())
    }
}

impl From<coven::CovenError> for TransferError {
    fn from(error: coven::CovenError) -> Self {
        Self::Database(error.into())
    }
}

impl From<crate::StorageMoveError> for TransferError {
    fn from(error: crate::StorageMoveError) -> Self {
        match error {
            bae_store::WriteError::Database(error) => Self::Database(error),
            error => Self::StorageMove(error),
        }
    }
}

impl From<crate::DownloadProgressError> for TransferError {
    fn from(error: crate::DownloadProgressError) -> Self {
        Self::Storage(error.to_string())
    }
}

impl From<bae_records::TrackAudioError> for TransferError {
    fn from(error: bae_records::TrackAudioError) -> Self {
        match error {
            bae_records::TrackAudioError::Database(error) => Self::Database(error),
            error => Self::TrackMapping(error.to_string()),
        }
    }
}

impl From<bae_records::ImageReadError> for TransferError {
    fn from(error: bae_records::ImageReadError) -> Self {
        match error {
            bae_records::ImageReadError::Database(error) => Self::Database(error),
            bae_records::ImageReadError::FileRead { operation, error } => {
                Self::FileRead { operation, error }
            }
            error @ bae_records::ImageReadError::CopySize { .. } => {
                Self::Internal(error.to_string())
            }
        }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
