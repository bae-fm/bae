use super::*;
use bae_diagnostics::{ErrorFields, TypedError, UiError, UiErrorCategory};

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

    /// The answer to `error` when a cause of it is a full disk, which is the
    /// same whatever operation met it.
    fn of_full_disk<E: TypedError + std::fmt::Display>(error: &E) -> Option<Self> {
        ErrorFields::of(error)
            .is_full_disk()
            .then(|| UiError::diagnostic(UiErrorCategory::DiskFull, error).into())
    }
}

impl std::fmt::Display for AutomationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind(), self.message())
    }
}

impl std::error::Error for AutomationError {}

impl From<bae_store::DbError> for AutomationError {
    fn from(value: bae_store::DbError) -> Self {
        UiError::of(UiErrorCategory::Database, &value).into()
    }
}

impl From<bae_transfers::TransferError> for AutomationError {
    fn from(value: bae_transfers::TransferError) -> Self {
        use bae_transfers::TransferError as E;
        if let Some(full) = Self::of_full_disk(&value) {
            return full;
        }
        match value {
            E::Database(e) => Self::Database(e.to_string()),
            E::Io(e) => Self::Unavailable(e.to_string()),
            error @ E::ReleaseMissing { .. } => Self::NotFound(error.to_string()),
            E::Export(e) | E::Save(e) => Self::Unavailable(e),
            E::SaveIo(e) => Self::Unavailable(e.to_string()),
            E::TrackMapping(e) => Self::Import(e),
            E::Storage(e) => Self::Unavailable(e),
            error @ (E::Closed(_) | E::FileRead { .. } | E::MoveToThisDevice(_)) => {
                Self::Unavailable(error.to_string())
            }
            error @ E::StorageMove(_) => UiError::diagnostic(error.category(), error).into(),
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
        if let Some(full) = Self::of_full_disk(&value) {
            return full;
        }
        match value {
            E::Database(e) => Self::Database(e.to_string()),
            // A call stops no save of its own: the library closed as it saved.
            error @ E::Stopped => Self::Unavailable(error.to_string()),
            // An import step's failure crosses as any import error does.
            error @ E::Import(_) => Self::Import(error.to_string()),
            error @ (E::ReleaseMissing { .. } | E::AlbumMissing { .. }) => {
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
                UiError::diagnostic(error.category(), error).into()
            }
        }
    }
}

impl From<UiError> for AutomationError {
    fn from(value: UiError) -> Self {
        // An MCP answer is no bug's report: it has no use for the fields.
        let UiError::Diagnostic { category, detail, fields: _ } = value;
        match category {
            UiErrorCategory::Database
            | UiErrorCategory::DatabaseBusy
            | UiErrorCategory::DatabaseDamaged => Self::Database(detail),
            UiErrorCategory::Import
            | UiErrorCategory::ImportData
            | UiErrorCategory::FolderScan
            | UiErrorCategory::PersonLookupFailed { .. }
            | UiErrorCategory::CatalogLookupFailed { .. }
            | UiErrorCategory::CatalogAnswerUnreadable { .. }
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
            UiErrorCategory::PlaylistGone
            | UiErrorCategory::PlaylistEntryGone
            | UiErrorCategory::TypedRowGone => Self::NotFound(detail),
            UiErrorCategory::Config
            | UiErrorCategory::NoCatalogAsked
            | UiErrorCategory::DiscogsKeyMissing
            | UiErrorCategory::UnreadablePicture
            | UiErrorCategory::InvalidEdit(_)
            | UiErrorCategory::WatchedFolderOverlap
            | UiErrorCategory::FilenamePatternInvalid
            | UiErrorCategory::FolderPatternInvalid => Self::Validation(detail),
            UiErrorCategory::Internal => Self::Internal(detail),
            UiErrorCategory::DeviceResetRequired
            | UiErrorCategory::DeviceRemoved
            | UiErrorCategory::SyncUpdateRequired
            | UiErrorCategory::DiskFull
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
    /// error's Display as the message, and one a full disk caused crosses as
    /// `unavailable`.
    fn from(value: ImportError) -> Self {
        UiError::of(UiErrorCategory::Import, &value).into()
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
