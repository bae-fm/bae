//! Why this device's last attempt to start sync failed, as
//! `sync_start_failure`'s columns hold it: the failure's class, and for a
//! storage failure coven's reason with what that reason names.

use super::fragments::StartFailure;
use super::*;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_diagnostics::{UiError, UiErrorCategory, UiErrorClass};
use coven::{DropboxAccess, OAuthAccess, StorageFailure, StorageLimit};
use rusqlite::types::Value;

/// Why a failed start could not be recorded.
#[derive(Debug, thiserror::Error)]
pub enum StartFailureRecordError {
    /// A start fails only in the classes coven's `SyncError` maps to, or as
    /// a panic (`Internal`, which coven's storage bug is too): the caller
    /// handed a failure in another, a bug of bae's.
    #[error("a sync start can't fail as {0:?}")]
    NotAStartFailure(UiErrorCategory),
    #[error(transparent)]
    Database(#[from] DbError),
}

impl TypedError for StartFailureRecordError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, StartFailureRecordError { NotAStartFailure, Database }));
        match self {
            Self::Database(error) => error.record(fields),
            Self::NotAStartFailure(_) => {}
        }
    }
}

/// A bug the store's write carried back, which the store reported as it
/// returned; a failure handed in the wrong class holds none.
impl bae_util::task_failure::ReportedBug for StartFailureRecordError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::NotAStartFailure(_) => None,
        }
    }
}

/// A failed start's class in `sync_start_failure`'s columns.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FailureColumns {
    category: &'static str,
    storage_failure: Option<&'static str>,
    required_access: Option<&'static str>,
    size_bytes: Option<i64>,
    limit_bytes: Option<i64>,
}

/// The host table that holds the failed start, and its one row's key.
const TABLE: &str = "sync_start_failure";
const SINGLETON: Value = Value::Integer(1);

impl FailureColumns {
    /// The row of these columns with `detail`, in the table's column order.
    fn row(&self, detail: String) -> Vec<Value> {
        let text = |value: Option<&'static str>| value.map_or(Value::Null, |v| v.to_owned().into());
        let integer = |value: Option<i64>| value.map_or(Value::Null, Value::Integer);
        vec![
            SINGLETON,
            self.category.to_owned().into(),
            text(self.storage_failure),
            text(self.required_access),
            integer(self.size_bytes),
            integer(self.limit_bytes),
            detail.into(),
        ]
    }

    fn plain(category: &'static str) -> Self {
        Self {
            category,
            storage_failure: None,
            required_access: None,
            size_bytes: None,
            limit_bytes: None,
        }
    }

    /// The columns of `category`. A start fails only in the classes coven's
    /// `SyncError` maps to, on a full disk (`DiskFull`), or as a panic
    /// (`Internal`); any other is a bug in the caller, refused rather than
    /// kept.
    fn of(category: &UiErrorCategory) -> Result<Self, StartFailureRecordError> {
        use UiErrorClass as K;
        if let UiErrorCategory::Storage(failure) = category {
            return Self::storage(*failure);
        }
        let class = category.class();
        match class {
            K::Database
            | K::DatabaseBusy
            | K::DatabaseDamaged
            | K::DiskFull
            | K::Config
            | K::Internal
            | K::SyncUpdateRequired
            | K::DeviceResetRequired
            | K::DeviceRemoved
            | K::MemberKeysReplaced
            | K::Membership
            | K::Keyring
            | K::KeyringLocked
            | K::KeychainEntitlementMissing
            | K::SavedRestoreCodesFull
            | K::SavedRestoreCodeTooLarge => Ok(Self::plain(class.name())),
            K::Storage
            | K::Import
            | K::ImportData
            | K::FolderScan
            | K::UnreadablePicture
            | K::CatalogLookupFailed
            | K::DiscogsKeyMissing
            | K::CatalogAnswerUnreadable
            | K::CandidateImportInProgress
            | K::CandidateBeingIdentified
            | K::NoCatalogAsked
            | K::FilesAlreadyImported
            | K::AlbumGone
            | K::PlaylistGone
            | K::PlaylistEntryGone
            | K::TypedRowGone
            | K::MetadataTrackCount
            | K::TiedMediums
            | K::ReleaseChangedSinceOpened
            | K::TrackDataWouldBeLost
            | K::ChangedMeanwhile
            | K::InvalidEdit
            | K::WatchedFolderOverlap
            | K::KeptByAComputer
            | K::FilenamePatternInvalid
            | K::FolderPatternInvalid
            | K::GroupingBlocked
            | K::Export
            | K::Save
            | K::StorageCheck
            | K::S3VersioningUnknown
            | K::S3VersioningUnsupported
            | K::StorageLocationChangeUnsupported
            | K::Credentials
            | K::Network
            | K::InviteJoining
            | K::StoreOwnerAccount
            | K::Renderer
            | K::AirPlayUnsupported
            | K::AirPlayUnreadableSettings
            | K::AirPlayPairingFailed
            | K::AirPlayLockedOut
            | K::AirPlayBusy
            | K::AirPlayBackOff
            | K::AirPlayNotPairing
            | K::AirPlayFull
            | K::AirPlayUnreachable
            | K::AirPlayHomeOnly
            | K::AirPlayAdminsOnly
            | K::AirPlayOwnerOnly
            | K::ReplacementUnfinished
            | K::RestoreRegistered
            | K::StorageSetupUndone
            | K::StorageSetupFinishing
            | K::DeletionUnfinished
            | K::DeletionSignInRequired
            | K::SignedOut
            | K::UnfinishedInstallationUnreadable => {
                Err(StartFailureRecordError::NotAStartFailure(category.clone()))
            }
        }
    }

    fn storage(failure: StorageFailure) -> Result<Self, StartFailureRecordError> {
        use StorageFailure as F;
        let mut columns = Self::plain(UiErrorClass::Storage.name());
        let name = match failure {
            F::ProviderUnavailable => "provider_unavailable",
            F::AccessNotRegistered { required } => {
                columns.required_access = Some(access_name(required));
                "access_not_registered"
            }
            F::AccessNotGranted { required } => {
                columns.required_access = Some(access_name(required));
                "access_not_granted"
            }
            F::DropboxAppFolderNotShareable => "dropbox_app_folder_not_shareable",
            F::ComputerNotReached => "computer_not_reached",
            F::ComputerUnavailable => "computer_unavailable",
            F::AnotherStore => "another_store",
            F::CatchUpRequired => "catch_up_required",
            F::Network => "network",
            F::Corrupted => "corrupted",
            F::Authentication => "authentication",
            F::PermissionDenied => "permission_denied",
            F::NotFound => "not_found",
            F::AlreadyExists => "already_exists",
            F::Conflict => "conflict",
            F::ContainerNotFound => "container_not_found",
            F::RegionMismatch => "region_mismatch",
            F::StoreExists => "store_exists",
            F::ClockSkew => "clock_skew",
            F::OwnLocationRequired => "own_location_required",
            F::QuotaExceeded => "quota_exceeded",
            F::StorageFull(coven::StorageFull { limit, amount, used }) => {
                columns.sizes(used, amount)?;
                match limit {
                    StorageLimit::Amount => "amount_full",
                    StorageLimit::Ended => "amount_ended",
                    StorageLimit::BoundFiles => "bound_files_full",
                    StorageLimit::SyncObjects => "sync_objects_full",
                }
            }
            F::RateLimited => "rate_limited",
            F::InvalidConfiguration => "invalid_configuration",
            F::Refused => "refused",
            F::Protocol => "protocol",
            F::InvalidPath => "invalid_path",
            F::InvalidRange => "invalid_range",
            F::NotStoreOwner => "not_store_owner",
            F::InviteeIsStoreOwner => "invitee_is_store_owner",
            F::AccountIdUnavailable => "account_id_unavailable",
            F::InvitationMismatch => "invitation_mismatch",
            F::SessionMismatch => "session_mismatch",
            F::SessionExpired => "session_expired",
            F::InvalidPart => "invalid_part",
            F::SingleRequestTooLarge { size, limit } => {
                columns.sizes(size, limit)?;
                "single_request_too_large"
            }
            F::CopyTooLarge { size, limit } => {
                columns.sizes(size, limit)?;
                "copy_too_large"
            }
            F::Encoding => "encoding",
            F::File => "file",
            F::MemberKeysMissing => "member_keys_missing",
            // `storage_category` classes coven's storage bug `internal`, and
            // the row keeps it as that class: never as a storage reason. It
            // classes a device's stop by what stopped it. Only an invite's
            // grant to the provider meets a refused sharing, and it ends that
            // invite, not sync's start (§5.6). A join alone meets an invite
            // that ended or a device not admitted, a file's read alone an
            // original that can't be read, and a setup alone a refused permit.
            F::Bug
            | F::PermitRefused(_)
            | F::SharingRefused(_)
            | F::Stopped(_)
            | F::NotAdmitted { .. }
            | F::InviteEnded
            | F::Original(_) => {
                return Err(StartFailureRecordError::NotAStartFailure(UiErrorCategory::Storage(
                    failure,
                )))
            }
        };
        columns.storage_failure = Some(name);
        Ok(columns)
    }

    fn sizes(&mut self, size: u64, limit: u64) -> Result<(), DbError> {
        self.size_bytes = Some(bae_store::query::to_i64(size, "size_bytes")?);
        self.limit_bytes = Some(bae_store::query::to_i64(limit, "limit_bytes")?);
        Ok(())
    }
}

fn access_name(access: OAuthAccess) -> &'static str {
    match access {
        OAuthAccess::Dropbox(DropboxAccess::AppFolder) => "dropbox_app_folder",
        OAuthAccess::Dropbox(DropboxAccess::FullDropbox) => "dropbox_full",
        OAuthAccess::OneDrive => "one_drive",
    }
}

/// A stored value that names no class: bae puts only the rows
/// `FailureColumns` builds, so it is a bug.
fn unnamed(column: &str, value: &str) -> DbError {
    DbError::unreadable(format!("sync_start_failure.{column}"), value)
}

/// A stored row, named back into the failure it records.
impl StartFailure {
    /// Why the last attempt to start sync failed.
    pub(super) fn into_error(self) -> Result<UiError, DbError> {
        let category = self.category()?;
        Ok(UiError::diagnostic(category, self.detail))
    }

    fn category(&self) -> Result<UiErrorCategory, DbError> {
        let unnamed_class = || unnamed("category", &self.category);
        let class = UiErrorClass::named(&self.category).ok_or_else(unnamed_class)?;
        if class == UiErrorClass::Storage {
            return Ok(UiErrorCategory::Storage(self.storage_failure()?));
        }
        UiErrorCategory::plain(class).ok_or_else(unnamed_class)
    }

    fn storage_failure(&self) -> Result<StorageFailure, DbError> {
        use StorageFailure as F;
        let name =
            self.storage_failure.as_deref().ok_or_else(|| unnamed("storage_failure", "NULL"))?;
        Ok(match name {
            "provider_unavailable" => F::ProviderUnavailable,
            "access_not_registered" => F::AccessNotRegistered { required: self.required_access()? },
            "access_not_granted" => F::AccessNotGranted { required: self.required_access()? },
            "dropbox_app_folder_not_shareable" => F::DropboxAppFolderNotShareable,
            "computer_not_reached" => F::ComputerNotReached,
            "computer_unavailable" => F::ComputerUnavailable,
            "another_store" => F::AnotherStore,
            "catch_up_required" => F::CatchUpRequired,
            "network" => F::Network,
            "corrupted" => F::Corrupted,
            "authentication" => F::Authentication,
            "permission_denied" => F::PermissionDenied,
            "not_found" => F::NotFound,
            "already_exists" => F::AlreadyExists,
            "conflict" => F::Conflict,
            "container_not_found" => F::ContainerNotFound,
            "region_mismatch" => F::RegionMismatch,
            "store_exists" => F::StoreExists,
            "clock_skew" => F::ClockSkew,
            "own_location_required" => F::OwnLocationRequired,
            "quota_exceeded" => F::QuotaExceeded,
            "amount_full" => self.storage_full(StorageLimit::Amount)?,
            "amount_ended" => self.storage_full(StorageLimit::Ended)?,
            "bound_files_full" => self.storage_full(StorageLimit::BoundFiles)?,
            "sync_objects_full" => self.storage_full(StorageLimit::SyncObjects)?,
            "rate_limited" => F::RateLimited,
            "invalid_configuration" => F::InvalidConfiguration,
            "refused" => F::Refused,
            "protocol" => F::Protocol,
            "invalid_path" => F::InvalidPath,
            "invalid_range" => F::InvalidRange,
            "not_store_owner" => F::NotStoreOwner,
            "invitee_is_store_owner" => F::InviteeIsStoreOwner,
            "account_id_unavailable" => F::AccountIdUnavailable,
            "invitation_mismatch" => F::InvitationMismatch,
            "session_mismatch" => F::SessionMismatch,
            "session_expired" => F::SessionExpired,
            "invalid_part" => F::InvalidPart,
            "single_request_too_large" => {
                let (size, limit) = self.sizes()?;
                F::SingleRequestTooLarge { size, limit }
            }
            "copy_too_large" => {
                let (size, limit) = self.sizes()?;
                F::CopyTooLarge { size, limit }
            }
            "encoding" => F::Encoding,
            "file" => F::File,
            "member_keys_missing" => F::MemberKeysMissing,
            other => return Err(unnamed("storage_failure", other)),
        })
    }

    fn required_access(&self) -> Result<OAuthAccess, DbError> {
        Ok(match self.required_access.as_deref() {
            Some("dropbox_app_folder") => OAuthAccess::Dropbox(DropboxAccess::AppFolder),
            Some("dropbox_full") => OAuthAccess::Dropbox(DropboxAccess::FullDropbox),
            Some("one_drive") => OAuthAccess::OneDrive,
            other => return Err(unnamed("required_access", &format!("{other:?}"))),
        })
    }

    fn storage_full(&self, limit: StorageLimit) -> Result<StorageFailure, DbError> {
        let (used, amount) = self.sizes()?;
        Ok(StorageFailure::StorageFull(coven::StorageFull { limit, amount, used }))
    }

    fn sizes(&self) -> Result<(u64, u64), DbError> {
        let bytes = |column: &str, value: Option<i64>| {
            value
                .and_then(|value| u64::try_from(value).ok())
                .ok_or_else(|| unnamed(column, &format!("{value:?}")))
        };
        Ok((bytes("size_bytes", self.size_bytes)?, bytes("limit_bytes", self.limit_bytes)?))
    }
}

impl SyncStatus {
    /// Record why starting sync failed.
    pub async fn record_sync_start_failure(
        &self,
        failure: UiError,
    ) -> Result<(), StartFailureRecordError> {
        // The row keeps the failure as text, so its fields end here.
        let UiError::Diagnostic { category, detail, fields: _ } = failure;
        let row = FailureColumns::of(&category)?.row(detail);
        self.store
            .change_host_tables(move |rows| {
                rows.put(TABLE, row);
            })
            .await?;
        Ok(())
    }

    /// Record that no failed start stands any more, as an attempt to start
    /// sync begins.
    pub async fn clear_sync_start_failure(&self) -> Result<(), DbError> {
        self.store.change_host_tables(|rows| rows.delete(TABLE, &[SINGLETON])).await
    }
}

#[cfg(test)]
#[path = "start_failure_tests.rs"]
mod tests;
