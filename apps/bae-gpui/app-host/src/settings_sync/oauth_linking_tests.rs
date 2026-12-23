use bae_gpui_bae_kit::BridgeCloudProvider;
use bae_gpui_services::oauth_linking::OAuthLinking;

#[test]
fn parses_every_provider() {
    let linking = OAuthLinking::parse(
        br#"{"dropbox":{"client_id":"dropbox-app"},"onedrive":{"client_id":"one-drive-app"}}"#,
    )
    .unwrap();
    assert_eq!(linking.dropbox_app_key.as_deref(), Some("dropbox-app"));
    assert_eq!(linking.onedrive_client_id.as_deref(), Some("one-drive-app"));
    assert_eq!(
        linking.storage_providers(),
        [BridgeCloudProvider::Dropbox, BridgeCloudProvider::OneDrive, BridgeCloudProvider::S3]
    );
}

#[test]
fn leaves_absent_providers_unregistered() {
    let linking = OAuthLinking::parse(br#"{"onedrive":{"client_id":"one-drive-app"}}"#).unwrap();
    assert!(linking.dropbox_app_key.is_none());
    assert_eq!(
        linking.storage_providers(),
        [BridgeCloudProvider::OneDrive, BridgeCloudProvider::S3]
    );
    let empty = OAuthLinking::parse(b"{}").unwrap();
    assert_eq!(empty.storage_providers(), [BridgeCloudProvider::S3]);
}

#[test]
fn rejects_missing_client_id() {
    assert!(OAuthLinking::parse(br#"{"dropbox":{}}"#).is_err());
}

#[test]
fn rejects_wrong_shape() {
    assert!(OAuthLinking::parse(br#"{"dropbox":"dropbox-app"}"#).is_err());
}

#[test]
fn rejects_invalid_json() {
    assert!(OAuthLinking::parse(b"{").is_err());
}
