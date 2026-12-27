use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_services::oauth_linking::OAuthLinking;

/// The text of the configuration error that rejects `settings`.
fn rejection(settings: &[u8]) -> String {
    match OAuthLinking::parse(settings) {
        Err(BridgeError::Diagnostic { category: BridgeErrorCategory::Config, detail, .. }) => {
            detail
        }
        Err(error) => panic!("{error}"),
        Ok(_) => panic!("the settings are rejected"),
    }
}

#[test]
fn parses_every_provider() {
    let linking = OAuthLinking::parse(
        br#"{"dropbox":{"client_id":"dropbox-app"},"onedrive":{"client_id":"one-drive-app"}}"#,
    )
    .unwrap();
    assert_eq!(linking.dropbox_app_key.as_deref(), Some("dropbox-app"));
    assert_eq!(linking.onedrive_client_id.as_deref(), Some("one-drive-app"));
}

#[test]
fn leaves_absent_providers_unregistered() {
    let linking = OAuthLinking::parse(br#"{"onedrive":{"client_id":"one-drive-app"}}"#).unwrap();
    assert!(linking.dropbox_app_key.is_none());
    assert_eq!(linking.onedrive_client_id.as_deref(), Some("one-drive-app"));
}

#[test]
fn rejects_missing_client_id() {
    let settings = br#"{"dropbox":{"client_id":"dropbox-app"},"onedrive":{}}"#;
    assert_eq!(rejection(settings), "Missing client_id for onedrive");
}

#[test]
fn rejects_wrong_shape() {
    let list = rejection(b"[1, 2, 3]");
    assert!(list.starts_with("Invalid provider settings at line"), "{list}");
    let entry = rejection(br#"{"dropbox":"dropbox-app"}"#);
    assert!(entry.starts_with("Invalid provider settings at line"), "{entry}");
}

#[test]
fn rejects_invalid_json() {
    let text = rejection(b"{");
    assert!(text.starts_with("Invalid provider settings at line"), "{text}");
}
