//! This module decides whether resetting a library from the cloud replaces
//! the data that caused a failure. bae-diagnostics decides this here, where
//! it knows the failure's class. When a library fails to open,
//! `bae_app_base::OpenFailure` offers *Reset from cloud…* if this answer is true
//! and the library has storage.

use super::UiErrorCategory;

impl UiErrorCategory {
    /// Whether the failure is in this device's copy of the library's data
    /// (the database refused the call, or its file is damaged), so replacing
    /// that copy from the cloud ends it. False for a failure that comes from
    /// the cloud, the network, the keychain, what was asked, or bae itself,
    /// which a new copy would meet again.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn reset_from_cloud_replaces(&self) -> bool {
        match self {
            Self::Database | Self::DatabaseDamaged => true,
            Self::Storage(..)
            | Self::StorageCheck { .. }
            | Self::S3VersioningUnknown(..)
            | Self::GroupingBlocked(..)
            | Self::DatabaseBusy
            | Self::CandidateBeingIdentified
            | Self::StorageSetupFinishing
            | Self::ChangedMeanwhile
            | Self::Import
            | Self::FolderScan
            | Self::PersonLookupFailed { .. }
            | Self::CatalogLookupFailed { .. }
            | Self::Network
            | Self::KeyringLocked
            | Self::Credentials
            | Self::Membership
            | Self::Config
            | Self::NoCatalogAsked
            | Self::DiscogsKeyMissing
            | Self::CatalogAnswerUnreadable { .. }
            | Self::Internal
            | Self::SyncUpdateRequired
            | Self::DeviceResetRequired
            | Self::DeviceRemoved
            | Self::ReplacementUnfinished(..)
            | Self::RestoreRegistered
            | Self::MemberKeysReplaced
            | Self::StorageSetupUndone
            | Self::DeletionUnfinished
            | Self::DeletionSignInRequired
            | Self::SignedOut(_)
            | Self::UnfinishedInstallationUnreadable { .. }
            | Self::StoreOwnerAccount
            | Self::InviteJoining
            | Self::ImportData
            | Self::UnreadablePicture
            | Self::CandidateImportInProgress
            | Self::FilesAlreadyImported
            | Self::AlbumGone
            | Self::PlaylistGone
            | Self::PlaylistEntryGone
            | Self::TypedRowGone
            | Self::MetadataTrackCount { .. }
            | Self::TiedMediums { .. }
            | Self::ReleaseChangedSinceOpened
            | Self::TrackDataWouldBeLost
            | Self::InvalidEdit(..)
            | Self::WatchedFolderOverlap
            | Self::FilenamePatternInvalid
            | Self::FolderPatternInvalid
            | Self::Export
            | Self::Save
            | Self::Renderer
            | Self::AirPlayUnsupported
            | Self::AirPlayUnreadableSettings
            | Self::AirPlayPairingFailed { .. }
            | Self::AirPlayLockedOut { .. }
            | Self::AirPlayBusy { .. }
            | Self::AirPlayBackOff { .. }
            | Self::AirPlayNotPairing { .. }
            | Self::AirPlayFull { .. }
            | Self::AirPlayUnreachable { .. }
            | Self::AirPlayHomeOnly { .. }
            | Self::AirPlayAdminsOnly { .. }
            | Self::AirPlayOwnerOnly { .. }
            | Self::S3VersioningUnsupported(..)
            | Self::StorageLocationChangeUnsupported
            | Self::Keyring
            | Self::KeychainEntitlementMissing
            | Self::SavedRestoreCodesFull
            // A new copy frees no space.
            | Self::DiskFull
            | Self::SavedRestoreCodeTooLarge => false,
        }
    }
}

#[cfg(test)]
#[path = "reset_tests.rs"]
mod tests;
