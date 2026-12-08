use super::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "message")]
pub enum AutomationError {
    Database(String),
    Import(String),
    NotFound(String),
    Validation(String),
    Unavailable(String),
    Timeout(String),
    Internal(String),
}

impl AutomationError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Database(_) => "database",
            Self::Import(_) => "import",
            Self::NotFound(_) => "not_found",
            Self::Validation(_) => "validation",
            Self::Unavailable(_) => "unavailable",
            Self::Timeout(_) => "timeout",
            Self::Internal(_) => "internal",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Database(message)
            | Self::Import(message)
            | Self::NotFound(message)
            | Self::Validation(message)
            | Self::Unavailable(message)
            | Self::Timeout(message)
            | Self::Internal(message) => message,
        }
    }

    pub(crate) fn import(message: impl Into<String>) -> Self {
        Self::Import(message.into())
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub(crate) fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }
}

impl std::fmt::Display for AutomationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind(), self.message())
    }
}

impl std::error::Error for AutomationError {}

impl From<LibraryError> for AutomationError {
    fn from(value: LibraryError) -> Self {
        match value {
            LibraryError::Database(e) => Self::Database(e.to_string()),
            LibraryError::Io(e) => Self::Unavailable(e.to_string()),
            // An import step's failure crosses as any import error does.
            LibraryError::Import(error) => Self::from(*error),
            error @ (LibraryError::ReleaseMissing { .. }
            | LibraryError::AlbumMissing { .. }
            | LibraryError::FileMissing { .. }) => Self::NotFound(error.to_string()),
            // A rejected metadata edit is the caller's bad input, not an import
            // failure — MCP sees it as `validation`, the kind it can act on.
            LibraryError::Edit(e) => Self::Validation(e.to_string()),
            LibraryError::TrackMapping(e) => Self::Import(e),
            LibraryError::Encryption(e) => Self::Unavailable(e.to_string()),
            LibraryError::Storage(e) => Self::Unavailable(e),
            error @ LibraryError::Tiles(_) => Self::Unavailable(error.to_string()),
            error @ LibraryError::Closed(_) => Self::Unavailable(error.to_string()),
            error @ LibraryError::FileRead { .. } => Self::Unavailable(error.to_string()),
            error @ (LibraryError::Cleanup { .. }
            | LibraryError::SetupDismiss(_)
            | LibraryError::AdminChangeDismiss(_)
            | LibraryError::RefusedInviteDismiss(_)
            | LibraryError::PrimaryRelease(_)
            | LibraryError::CreditName(_)
            | LibraryError::PersonEdit(_)
            | LibraryError::PictureImage { .. }
            | LibraryError::PersonLookup(_)
            | LibraryError::Deletion(_)
            | LibraryError::Identity(_)
            | LibraryError::ImageWrite(_)) => {
                bae_diagnostics::UiError::diagnostic(error.category(), error).into()
            }
            LibraryError::Playback(e) => Self::Unavailable(e),
            LibraryError::Internal(e) => Self::Internal(e),
            LibraryError::AppDir(e) => Self::Internal(e.to_string()),
            LibraryError::Preferences(e) => Self::Internal(e.to_string()),
            LibraryError::Keyring(e) => Self::Unavailable(e.to_string()),
            LibraryError::StorageAccess(e) => Self::Unavailable(e.to_string()),
            LibraryError::StorageSetup(e) => Self::Unavailable(e.to_string()),
            LibraryError::CloudUnlock(e) => Self::Unavailable(e.to_string()),
            LibraryError::Sync(e) => Self::Unavailable(e.to_string()),
            error @ LibraryError::InviteJoining(_) => Self::Unavailable(error.to_string()),
            LibraryError::RetryBlockedOperation(e) => Self::Unavailable(e.to_string()),
            LibraryError::Validation(e) => Self::Validation(e),
        }
    }
}

impl From<bae_store::DbError> for AutomationError {
    fn from(value: bae_store::DbError) -> Self {
        Self::Database(value.to_string())
    }
}

impl From<bae_transfers::TransferError> for AutomationError {
    fn from(value: bae_transfers::TransferError) -> Self {
        use bae_transfers::TransferError as E;
        match value {
            E::Database(e) => Self::Database(e.to_string()),
            E::Io(e) => Self::Unavailable(e.to_string()),
            error @ E::ReleaseMissing { .. } => Self::NotFound(error.to_string()),
            E::Export(e) | E::Save(e) => Self::Unavailable(e),
            E::TrackMapping(e) => Self::Import(e),
            E::Storage(e) => Self::Unavailable(e),
            error @ (E::Closed(_) | E::FileRead { .. } | E::MoveToThisDevice(_)) => {
                Self::Unavailable(error.to_string())
            }
            error @ E::StorageMove(_) => {
                bae_diagnostics::UiError::diagnostic(error.category(), error).into()
            }
            E::Internal(e) => Self::Internal(e),
            error @ (E::Panicked(_) | E::Unfinished(_)) => Self::Internal(error.to_string()),
            E::Preferences(e) => Self::Internal(e.to_string()),
            E::Sync(e) => Self::Unavailable(e.to_string()),
            E::Validation(e) => Self::Validation(e),
            error @ (E::FilenamePattern(_) | E::FolderPattern(_)) => {
                Self::Validation(error.to_string())
            }
        }
    }
}

impl From<bae_import::ReleaseEditError> for AutomationError {
    fn from(value: bae_import::ReleaseEditError) -> Self {
        use bae_import::ReleaseEditError as E;
        match value {
            E::Database(e) => Self::Database(e.to_string()),
            // An import step's failure crosses as any import error does.
            E::Import(error) => Self::from(*error),
            error @ (E::ReleaseMissing { .. } | E::AlbumMissing { .. } | E::RowMissing(_)) => {
                Self::NotFound(error.to_string())
            }
            // An edit of another number of tracks than the release holds is
            // the caller's to compose again.
            error @ E::TrackCountChanged { .. } => Self::Validation(error.to_string()),
            // A rejected metadata edit is the caller's bad input, not an import
            // failure — MCP sees it as `validation`, the kind it can act on.
            E::Edit(e) => Self::Validation(e.to_string()),
            error @ (E::Load(_) | E::NoAlbumArtist { .. } | E::Unfinished(_)) => {
                Self::Internal(error.to_string())
            }
            // Another write reached the release between this call's open and
            // its save; calling again works on what the library holds now.
            error @ (E::Stale { .. }
            | E::TrackDataWouldBeLost { .. }
            | E::ChangedDuringEdit { .. }) => Self::Import(error.to_string()),
            error
            @ (E::PeopleChanged | E::Identity(_) | E::PersonLookup(_) | E::Cleanup { .. }) => {
                bae_diagnostics::UiError::diagnostic(error.category(), error).into()
            }
        }
    }
}

impl From<bae_diagnostics::UiError> for AutomationError {
    fn from(value: bae_diagnostics::UiError) -> Self {
        use bae_diagnostics::{UiError, UiErrorCategory};
        let UiError::Diagnostic { category, detail } = value;
        match category {
            UiErrorCategory::Database
            | UiErrorCategory::DatabaseBusy
            | UiErrorCategory::DatabaseDamaged => Self::Database(detail),
            UiErrorCategory::Import
            | UiErrorCategory::ImportData
            | UiErrorCategory::PersonLookupFailed { .. }
            | UiErrorCategory::CandidateImportInProgress
            | UiErrorCategory::CandidateBeingIdentified
            | UiErrorCategory::FilesAlreadyImported
            | UiErrorCategory::AlbumGone
            | UiErrorCategory::MetadataTrackCount { .. }
            | UiErrorCategory::TiedMediums { .. }
            | UiErrorCategory::ReleaseChangedSinceOpened
            | UiErrorCategory::TrackDataWouldBeLost
            | UiErrorCategory::ChangedMeanwhile
            | UiErrorCategory::GroupingBlocked(_) => Self::Import(detail),
            UiErrorCategory::Config
            | UiErrorCategory::InvalidEdit(_)
            | UiErrorCategory::WatchedFolderOverlap
            | UiErrorCategory::FilenamePatternInvalid
            | UiErrorCategory::FolderPatternInvalid => Self::Validation(detail),
            UiErrorCategory::Internal => Self::Internal(detail),
            UiErrorCategory::DeviceResetRequired
            | UiErrorCategory::DeviceRemoved
            | UiErrorCategory::SyncUpdateRequired
            | UiErrorCategory::Export
            | UiErrorCategory::Save
            | UiErrorCategory::Storage(_)
            | UiErrorCategory::StorageCheck { .. }
            | UiErrorCategory::S3VersioningUnknown(_)
            | UiErrorCategory::S3VersioningUnsupported(_)
            | UiErrorCategory::StorageLocationChangeUnsupported
            | UiErrorCategory::Credentials
            | UiErrorCategory::SignedOut(_)
            | UiErrorCategory::Network
            | UiErrorCategory::Keyring
            | UiErrorCategory::KeyringLocked
            | UiErrorCategory::KeychainEntitlementMissing
            | UiErrorCategory::SavedRestoreCodesFull
            | UiErrorCategory::SavedRestoreCodeTooLarge
            | UiErrorCategory::Membership
            | UiErrorCategory::InviteJoining
            | UiErrorCategory::StoreOwnerAccount
            | UiErrorCategory::Renderer
            | UiErrorCategory::AirPlayUnsupported
            | UiErrorCategory::AirPlayUnreadableSettings
            | UiErrorCategory::AirPlayPairingFailed { .. }
            | UiErrorCategory::AirPlayLockedOut { .. }
            | UiErrorCategory::AirPlayBusy { .. }
            | UiErrorCategory::AirPlayBackOff { .. }
            | UiErrorCategory::AirPlayNotPairing { .. }
            | UiErrorCategory::AirPlayFull { .. }
            | UiErrorCategory::AirPlayUnreachable { .. }
            | UiErrorCategory::AirPlayHomeOnly { .. }
            | UiErrorCategory::AirPlayAdminsOnly { .. }
            | UiErrorCategory::AirPlayOwnerOnly { .. }
            | UiErrorCategory::ReplacementUnfinished(_)
            | UiErrorCategory::RestoreRegistered
            | UiErrorCategory::MemberKeysReplaced
            | UiErrorCategory::StorageSetupUndone
            | UiErrorCategory::StorageSetupFinishing
            | UiErrorCategory::DeletionUnfinished
            | UiErrorCategory::DeletionSignInRequired
            | UiErrorCategory::UnfinishedInstallationUnreadable { .. } => Self::Unavailable(detail),
        }
    }
}

impl From<ImportError> for AutomationError {
    /// Import failures cross as an opaque `import` error carrying the typed
    /// error's Display as the message.
    fn from(value: ImportError) -> Self {
        Self::Import(value.to_string())
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
