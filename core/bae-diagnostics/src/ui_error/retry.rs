//! Whether making the same call again can get past a failure: the one
//! answer every surface offers *Retry* by, decided where the class is known.

use super::{GroupingBlockReason, UiErrorCategory};

impl UiErrorCategory {
    /// Whether the same call, made again with nothing else changed in bae,
    /// can succeed: its cause can end by itself (a busy database, the network,
    /// work still under way) or outside bae (an unlocked keychain, space at
    /// the provider). False when the cause is in what was asked (a file that
    /// doesn't parse, an edit to fix), in this device's copy (damage, a
    /// removal, a reset it needs), in bae itself (a bug), or calls for another
    /// call (signing in with another account, finishing a reset).
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn retry_can_help(&self) -> bool {
        match self {
            Self::Storage(failure)
            | Self::StorageCheck { failure, .. }
            | Self::S3VersioningUnknown(failure) => storage_retry_can_help(*failure),
            Self::GroupingBlocked(reason) => match reason {
                // The download finishes by itself.
                GroupingBlockReason::FolderFilesDownloading => true,
                // The person combines the folders again or separates a
                // release first.
                GroupingBlockReason::SourceChanged
                | GroupingBlockReason::SourceGone
                | GroupingBlockReason::FolderFilesTaken
                | GroupingBlockReason::FolderFilesContested => false,
            },
            // Busy or contended, or work under way that ends by itself.
            Self::DatabaseBusy
            // The person can free space.
            | Self::DiskFull
            | Self::CandidateBeingIdentified
            | Self::StorageSetupFinishing
            // What the call acted on changed; asking again acts on what
            // stands now.
            | Self::ChangedMeanwhile
            // A file that couldn't be read, or what an import was prepared
            // against changing before its write, or a catalog that couldn't
            // answer a lookup.
            | Self::Import
            // A folder that the next scan may read.
            | Self::FolderScan
            | Self::CatalogLookupFailed { .. }
            // The network, the keychain locked this second, a sign-in the
            // provider timed out or the person declined, a membership step
            // waiting on a key or a reload.
            | Self::Network
            | Self::KeyringLocked
            | Self::Credentials
            | Self::Membership
            // A receiver done pairing with another device, one whose asked
            // wait has passed, or one that can be reached again.
            | Self::AirPlayBusy { .. }
            | Self::AirPlayBackOff { .. }
            | Self::AirPlayUnreachable { .. } => true,
            // Refused, damaged, or a bug: the same call fails the same way.
            Self::Database
            | Self::DatabaseDamaged
            | Self::Config
            | Self::NoCatalogAsked
            | Self::DiscogsKeyMissing
            | Self::CatalogAnswerUnreadable { .. }
            | Self::Internal
            // Only another call answers these: updating the app, resetting
            // or removing this device, finishing a reset, a restore or a
            // removal, signing in again first, setting storage up again.
            | Self::SyncUpdateRequired
            | Self::DeviceResetRequired
            | Self::DeviceRemoved
            | Self::ReplacementUnfinished(_)
            | Self::RestoreRegistered
            | Self::MemberKeysReplaced
            | Self::StorageSetupUndone
            | Self::DeletionUnfinished
            | Self::DeletionSignInRequired
            | Self::SignedOut(_)
            | Self::UnfinishedInstallationUnreadable { .. }
            | Self::StoreOwnerAccount
            | Self::InviteJoining
            // What was asked is what fails: the source's own bytes, an
            // import already running or done, a release that doesn't fit, an
            // edit to fix, a folder to choose again, a save over a release
            // that changed since its editor opened.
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
            | Self::InvalidEdit(_)
            | Self::WatchedFolderOverlap
            | Self::KeptByAComputer
            | Self::FilenamePatternInvalid
            | Self::FolderPatternInvalid
            // An export or a save whose cause bae doesn't know, a device or
            // receiver that refused or can't be driven.
            | Self::Export
            | Self::Save
            | Self::Renderer
            | Self::AirPlayUnsupported
            | Self::AirPlayUnreadableSettings
            | Self::AirPlayPairingFailed { .. }
            | Self::AirPlayLockedOut { .. }
            | Self::AirPlayNotPairing { .. }
            | Self::AirPlayFull { .. }
            | Self::AirPlayHomeOnly { .. }
            | Self::AirPlayAdminsOnly { .. }
            | Self::AirPlayOwnerOnly { .. }
            // The storage location or bucket as it is, and the keychain or
            // Block Store as this build and phone have them.
            | Self::S3VersioningUnsupported(_)
            | Self::StorageLocationChangeUnsupported
            | Self::Keyring
            | Self::KeychainEntitlementMissing
            | Self::SavedRestoreCodesFull
            | Self::SavedRestoreCodeTooLarge => false,
        }
    }
}

/// Whether a provider failure can end by itself, as coven retries it
/// (coven's own split of what clears by itself, by a person, or never): the
/// network, throttling, a conflict or a session another request ended, an
/// object not there yet, a transfer that changed a read, the provider's quota,
/// a local file, catching up first, or the computer that keeps the library
/// asleep or without an original. A refusal of the credentials, the
/// location or the request itself never passes as asked.
#[deny(clippy::wildcard_enum_match_arm)]
fn storage_retry_can_help(failure: coven::StorageFailure) -> bool {
    use coven::StorageFailure as F;
    match failure {
        F::Network
        | F::Corrupted
        | F::Conflict
        | F::RateLimited
        | F::NotFound
        | F::SessionExpired
        | F::CatchUpRequired
        | F::QuotaExceeded
        | F::StorageFull(_)
        | F::File
        | F::ComputerNotReached
        | F::ComputerUnavailable
        | F::Original(_) => true,
        F::Authentication
        | F::PermissionDenied
        | F::AccessNotRegistered { .. }
        | F::AccessNotGranted { .. }
        | F::ContainerNotFound
        | F::RegionMismatch
        | F::ClockSkew
        | F::InvalidConfiguration
        | F::NotStoreOwner
        | F::AccountIdUnavailable
        | F::ProviderUnavailable
        | F::MemberKeysMissing
        | F::DropboxAppFolderNotShareable
        | F::AnotherStore
        | F::PermitRefused(_)
        | F::Stopped(_)
        | F::NotAdmitted { .. }
        | F::InviteEnded
        | F::AlreadyExists
        | F::StoreExists
        | F::OwnLocationRequired
        | F::Refused
        | F::Protocol
        | F::InvalidPath
        | F::InvalidRange
        | F::InviteeIsStoreOwner
        | F::InvitationMismatch
        | F::SessionMismatch
        | F::InvalidPart
        | F::SingleRequestTooLarge { .. }
        | F::CopyTooLarge { .. }
        | F::Encoding
        | F::SharingRefused(_)
        // A bug in coven's storage work, which the same call meets again.
        | F::Bug => false,
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
