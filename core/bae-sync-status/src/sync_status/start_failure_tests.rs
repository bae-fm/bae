//! `sync_start_failure`: a failed start's class in columns, read back as the
//! category the status line words, and refused outside the classes a start
//! can fail in.

use super::*;
use bae_diagnostics::{UiError, UiErrorCategory as C};
use bae_store::test_fixtures::temp_db;
use coven::{DropboxAccess, OAuthAccess, StorageFailure as F, StorageFull, StorageLimit};

fn failure(category: C) -> UiError {
    UiError::diagnostic(category, "the start failed")
}

/// The failed start the store reads back.
async fn read_back(store: &Store) -> Option<UiError> {
    store.read(|sql| sync_status_on(&sql)).await.unwrap().error
}

/// Every class a start can fail in, and every storage reason with each
/// value it names, comes back as written.
#[tokio::test]
async fn every_class_a_start_fails_in_reads_back_as_written() {
    let (db, _tmp) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let sync_status = crate::test_fixtures::test_sync_status(&db);
    let storage = [
        F::ProviderUnavailable,
        F::AccessNotRegistered { required: OAuthAccess::Dropbox(DropboxAccess::AppFolder) },
        F::AccessNotGranted { required: OAuthAccess::Dropbox(DropboxAccess::FullDropbox) },
        F::AccessNotGranted { required: OAuthAccess::OneDrive },
        F::DropboxAppFolderNotShareable,
        F::CatchUpRequired,
        F::Network,
        F::Corrupted,
        F::Authentication,
        F::PermissionDenied,
        F::NotFound,
        F::AlreadyExists,
        F::Conflict,
        F::ContainerNotFound,
        F::RegionMismatch,
        F::StoreExists,
        F::ClockSkew,
        F::OwnLocationRequired,
        F::QuotaExceeded,
        F::RateLimited,
        F::InvalidConfiguration,
        F::Refused,
        F::Protocol,
        F::InvalidPath,
        F::InvalidRange,
        F::NotStoreOwner,
        F::InviteeIsStoreOwner,
        F::AccountIdUnavailable,
        F::InvitationMismatch,
        F::SessionMismatch,
        F::SessionExpired,
        F::InvalidPart,
        F::SingleRequestTooLarge { size: 6 << 30, limit: 5 << 30 },
        F::CopyTooLarge { size: 6 << 30, limit: 5 << 30 },
        F::Encoding,
        F::File,
        F::MemberKeysMissing,
        F::StorageFull(StorageFull { limit: StorageLimit::Amount, amount: 9, used: 8 }),
        F::StorageFull(StorageFull { limit: StorageLimit::Ended, amount: 7, used: 6 }),
        F::StorageFull(StorageFull { limit: StorageLimit::BoundFiles, amount: 5, used: 4 }),
        F::StorageFull(StorageFull { limit: StorageLimit::SyncObjects, amount: 3, used: 2 }),
    ];
    let categories = [
        C::Database,
        C::DatabaseBusy,
        C::DatabaseDamaged,
        C::Config,
        C::Internal,
        C::SyncUpdateRequired,
        C::DeviceResetRequired,
        C::DeviceRemoved,
        C::Membership,
        C::Keyring,
        C::KeyringLocked,
        C::KeychainEntitlementMissing,
        C::SavedRestoreCodesFull,
        C::SavedRestoreCodeTooLarge,
    ]
    .into_iter()
    .chain(storage.into_iter().map(C::Storage));
    for category in categories {
        sync_status.record_sync_start_failure(failure(category.clone())).await.unwrap();
        assert_eq!(read_back(&db).await, Some(failure(category)));
    }
    sync_status.clear_sync_start_failure().await.unwrap();
    assert_eq!(read_back(&db).await, None);
}

#[tokio::test]
async fn a_start_that_met_a_full_disk_reads_back_as_written() {
    let (db, _tmp) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let sync_status = crate::test_fixtures::test_sync_status(&db);
    sync_status.record_sync_start_failure(failure(C::DiskFull)).await.unwrap();
    assert_eq!(read_back(&db).await, Some(failure(C::DiskFull)));
}

/// A class no start fails in is a caller's bug: refused, and the failure
/// already standing is left as it was. So is coven's storage bug kept as a
/// storage reason, which is `internal`.
#[tokio::test]
async fn a_class_no_start_fails_in_is_refused() {
    let (db, _tmp) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let sync_status = crate::test_fixtures::test_sync_status(&db);
    sync_status.record_sync_start_failure(failure(C::KeyringLocked)).await.unwrap();
    for category in [C::ReleaseChangedSinceOpened, C::Storage(F::Bug)] {
        let refused = sync_status.record_sync_start_failure(failure(category.clone())).await;
        assert!(
            matches!(&refused, Err(StartFailureRecordError::NotAStartFailure(refused)) if *refused == category),
            "{refused:?}"
        );
        assert_eq!(read_back(&db).await, Some(failure(C::KeyringLocked)));
    }
}
