//! The servers' secrets: each is kept in the keychain, read back as stored,
//! and the MCP token is generated once.

use super::*;
use bae_store::test_fixtures::temp_db;

fn secrets(store: &Store) -> ServerSecrets {
    ServerSecrets::new(store.clone(), bae_diagnostics::Diagnostics::noop())
}

#[tokio::test]
async fn mcp_token_is_keyring_backed_and_sets_target() {
    let (store, _temp_dir) = temp_db(crate::TEST_SCHEMA).await;
    let secrets = secrets(&store);
    assert!(secrets.mcp_token().await.unwrap().is_none());

    let token = secrets.ensure_mcp_token().await.unwrap();
    assert_eq!(token.len(), 64);
    assert!(token.chars().all(|ch| ch.is_ascii_hexdigit()));
    assert_eq!(secrets.ensure_mcp_token().await.unwrap(), token);

    let replacement = "a".repeat(64);
    secrets.set_mcp_token(replacement.clone()).await.unwrap();
    assert_eq!(secrets.mcp_token().await.unwrap().as_deref(), Some(replacement.as_str()));
}

#[tokio::test]
async fn subsonic_password_is_keyring_backed() {
    let (store, _temp_dir) = temp_db(crate::TEST_SCHEMA).await;
    let secrets = secrets(&store);
    assert!(secrets.subsonic_password().await.unwrap().is_none());

    secrets.set_subsonic_password("s3cret".to_string()).await.unwrap();
    assert_eq!(secrets.subsonic_password().await.unwrap().as_deref(), Some("s3cret"));

    secrets.set_subsonic_password("rotated".to_string()).await.unwrap();
    assert_eq!(secrets.subsonic_password().await.unwrap().as_deref(), Some("rotated"));
}
