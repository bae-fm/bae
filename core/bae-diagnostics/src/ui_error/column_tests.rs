use super::*;

/// Every failure class reads back as the class it was stored as.
#[test]
fn every_failure_class_reads_back_as_itself() {
    use coven::StorageFailure as F;
    use GroupingBlockReason as B;
    use UiErrorCategory as C;
    let classes = [
        C::Database,
        C::DatabaseBusy,
        C::DatabaseDamaged,
        C::Config,
        C::Internal,
        C::SyncUpdateRequired,
        C::DeviceResetRequired,
        C::DeviceRemoved,
        C::Import,
        C::ImportData,
        C::DiscogsKeyMissing,
        C::CatalogAnswerUnreadable { catalog: "Cover Art Archive".into() },
        C::CandidateImportInProgress,
        C::CandidateBeingIdentified,
        C::FilesAlreadyImported,
        C::AlbumGone,
        C::PlaylistGone,
        C::PlaylistEntryGone,
        C::TypedRowGone,
        C::MetadataTrackCount { folder_tracks: 12, release_tracks: 10 },
        C::TiedMediums {
            sides: vec![
                bae_types::mediums::SideHeading::Sided { side_letter: "C".to_owned() },
                bae_types::mediums::SideHeading::Disc { disc: 4 },
            ],
        },
        C::ReleaseChangedSinceOpened,
        C::ChangedMeanwhile,
        C::WatchedFolderOverlap,
        C::InvalidEdit(EditValidationError::EmptyAlbumTitle),
        C::InvalidEdit(EditValidationError::NoAlbumPerson),
        C::InvalidEdit(EditValidationError::EmptyPersonName),
        C::InvalidEdit(EditValidationError::InvalidYear),
        C::GroupingBlocked(B::SourceChanged),
        C::GroupingBlocked(B::SourceGone),
        C::GroupingBlocked(B::FolderFilesTaken),
        C::GroupingBlocked(B::FolderFilesContested),
        C::GroupingBlocked(B::FolderFilesDownloading),
        C::Export,
        C::Save,
        C::StorageCheck { check: coven::StorageCheck::CreateOnce, failure: F::Protocol },
        C::S3VersioningUnsupported(coven::S3BucketVersioning::Enabled),
        C::S3VersioningUnknown(F::PermissionDenied),
        C::StorageLocationChangeUnsupported,
        C::Storage(F::Authentication),
        C::Storage(F::PermissionDenied),
        C::Storage(F::ContainerNotFound),
        C::Storage(F::RegionMismatch),
        C::Storage(F::QuotaExceeded),
        C::Storage(F::InvalidConfiguration),
        C::Storage(F::StoreExists),
        C::Storage(F::Network),
        C::Storage(F::MemberKeysMissing),
        C::Storage(F::File),
        C::Storage(F::Protocol),
        C::Credentials,
        C::Network,
        C::Keyring,
        C::KeyringLocked,
        C::KeychainEntitlementMissing,
        C::SavedRestoreCodesFull,
        C::SavedRestoreCodeTooLarge,
        C::Membership,
        C::InviteJoining,
        C::StoreOwnerAccount,
        C::Renderer,
        C::AirPlayUnsupported,
        C::AirPlayUnreadableSettings,
        C::AirPlayPairingFailed { receiver: "Speaker 2.1".into() },
        C::AirPlayLockedOut { receiver: "Speaker 2.1".into() },
        C::AirPlayBusy { receiver: "Speaker 2.1".into() },
        C::AirPlayBackOff { receiver: "Speaker 2.1".into(), seconds: 30 },
        C::AirPlayNotPairing { receiver: "Speaker 2.1".into() },
        C::AirPlayFull { receiver: "Speaker 2.1".into() },
        C::AirPlayUnreachable { receiver: "Speaker 2.1".into() },
        C::AirPlayHomeOnly { receiver: "Speaker 2.1".into() },
        C::AirPlayAdminsOnly { receiver: "Speaker 2.1".into() },
        C::AirPlayOwnerOnly { receiver: "Speaker 2.1".into() },
        C::PersonLookupFailed { person: "Test Person Jr.".into() },
        C::ReplacementUnfinished(coven::ReplacedBy::Reset),
        C::ReplacementUnfinished(coven::ReplacedBy::Restore),
        C::RestoreRegistered,
        C::MemberKeysReplaced,
        C::StorageSetupUndone,
        C::StorageSetupFinishing,
        C::DeletionUnfinished,
        C::DeletionSignInRequired,
        C::SignedOut(coven::CloudProvider::Dropbox),
        C::UnfinishedInstallationUnreadable {
            library_id: "3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81".into(),
        },
    ];
    for class in classes {
        assert_eq!(category_of(&category_column(class.clone())).unwrap(), class);
    }
    assert!(category_of("grouping_blocked.nowhere").is_err());
    assert!(category_of("nothing").is_err());
}

#[test]
fn the_disk_full_class_reads_back_as_itself() {
    let class = UiErrorCategory::DiskFull;
    assert_eq!(category_of(&category_column(class.clone())).unwrap(), class);
}

#[test]
fn the_folder_scan_class_reads_back_as_itself() {
    let class = UiErrorCategory::FolderScan;
    assert_eq!(category_of(&category_column(class.clone())).unwrap(), class);
}

#[test]
fn the_no_catalog_asked_class_reads_back_as_itself() {
    let class = UiErrorCategory::NoCatalogAsked;
    assert_eq!(category_of(&category_column(class.clone())).unwrap(), class);
}

/// The class keeps a catalog's name that contains the column's separator, and
/// the status the catalog answered with.
#[test]
fn a_catalog_error_answer_reads_back_as_itself() {
    let class = UiErrorCategory::CatalogLookupFailed {
        catalog: "Example.com Catalog".into(),
        failure: crate::LookupFailure::Provider { status: Some(503) },
    };
    assert_eq!(category_of(&category_column(class.clone())).unwrap(), class);
}

#[test]
fn an_unreachable_catalog_reads_back_as_itself() {
    let class = UiErrorCategory::CatalogLookupFailed {
        catalog: "Discogs".into(),
        failure: crate::LookupFailure::Network,
    };
    assert_eq!(category_of(&category_column(class.clone())).unwrap(), class);
}
