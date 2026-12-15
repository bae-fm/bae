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

#[test]
fn the_recorded_location_and_access_cross_to_the_apps() {
    let location = location(Some(coven::StorageConfig::Dropbox {
        location: coven::DropboxLocation::AppFolder,
        account_label: Some("Account Name".into()),
        folder_label: None,
    }));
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
