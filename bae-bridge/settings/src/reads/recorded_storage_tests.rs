//! The storage the library records, as the settings screens read it.

use super::*;
use bae_store::test_fixtures::temp_db;

#[tokio::test]
async fn a_new_library_records_no_storage_and_no_access() {
    let (store, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let recorded = recorded_storage(&store).await.unwrap();
    assert_eq!(recorded.location, None);
    assert_eq!(recorded.access, None);
}

/// The computer that keeps the library is *this Mac* on its own screens, also
/// once the library knows its name, and has that name on the other devices.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_computer_that_keeps_the_library_has_its_name_on_the_other_devices_alone() {
    use bae_app_base::test_libraries::kept_computer::{KeepingComputer, NewDevice};

    let computer = KeepingComputer::new().await;
    let here = recorded_storage(computer.device.library.store()).await.unwrap();
    assert_eq!(here.location, Some(BridgeStorageLocation::KEPT_HERE));

    let other = NewDevice::new().restored(&computer.restore_code().await).await;
    let there = recorded_storage(other.library.store()).await.unwrap();
    assert!(
        matches!(there.location, Some(BridgeStorageLocation::OwnComputer { computer: Some(_) })),
        "{there:?}"
    );
    other.close().await;
    computer.close().await;
}

/// A record of another computer that lacks its name is damaged: read as this
/// computer, it would hide what a library kept elsewhere offers.
#[test]
fn a_computer_without_a_name_is_not_this_one() {
    let key = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    let nameless = coven::StorageConfig::kept_by(key.to_owned().try_into().unwrap());
    assert!(location(Some(nameless.clone()), false).is_err());
    assert_eq!(location(Some(nameless), true).unwrap(), Some(BridgeStorageLocation::KEPT_HERE));
}

#[test]
fn the_recorded_location_and_access_cross_to_the_apps() {
    let dropbox = coven::StorageConfig::Dropbox {
        location: coven::DropboxLocation::AppFolder,
        account_label: Some("Account Name".into()),
        folder_label: None,
    };
    let location = location(Some(dropbox), false).unwrap();
    assert!(matches!(
        location,
        Some(BridgeStorageLocation::Dropbox { account_label: Some(label), .. })
            if label == "Account Name"
    ));

    let access = access(None, Some("AKIAEXAMPLE".to_string())).unwrap();
    assert!(matches!(
        access,
        Some(BridgeMemberAccess::S3AccessKey { access_key_id }) if access_key_id == "AKIAEXAMPLE"
    ));
}
