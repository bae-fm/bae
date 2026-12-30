//! A Discogs key's check, which reads and writes the preferences row.

use crate::manager::tests::*;

/// Revalidation surfaces the config-says-stored/keyring-empty mismatch as an
/// error, not a swallowed warning — the one torn state our writes can't produce
/// but external tampering can.
#[tokio::test]
async fn revalidate_errors_when_config_claims_a_key_the_keyring_lacks() {
    use bae_preferences::DiscogsValidation;

    let (test, _temp_dir) = setup_test_manager().await;

    // Config claims an Unvalidated key; the keyring has none — the torn state.
    test.library
        .preferences()
        .edit(|prefs| {
            prefs.record_discogs_key(DiscogsValidation::Unvalidated);
            Ok(())
        })
        .await
        .unwrap();

    let handle = test.library.start_import().await.unwrap();

    assert!(
        handle.revalidate_discogs_token().await.is_err(),
        "a stored-but-keyless config must fail revalidation, not warn and continue",
    );
}

/// A key checked while Discogs cannot be reached is stored unvalidated, and
/// the save says it was offline; asking again while still offline leaves the
/// key unvalidated.
#[tokio::test]
async fn a_key_checked_offline_is_stored_unvalidated() {
    use bae_catalogs::discogs::client::DiscogsError;
    use bae_catalogs::providers::DiscogsCheck;
    use bae_preferences::DiscogsValidation;

    let (test, _temp_dir) = setup_test_manager().await;

    let manager = test.library.manager();
    let handle = test.library.start_import().await.unwrap();

    let outcome = handle
        .save_discogs_token("discogs-test-key")
        .await
        .expect("the key is stored though it could not be checked");
    let DiscogsCheck::Offline(reason) = outcome else {
        panic!("an unreachable Discogs leaves the key unchecked: {outcome:?}");
    };
    assert!(matches!(reason, DiscogsError::Transport(_)), "{reason}");
    assert_eq!(manager.preferences().await.unwrap().discogs, Some(DiscogsValidation::Unvalidated));

    handle.revalidate_discogs_token().await.expect("still offline is not a failure");
    assert_eq!(manager.preferences().await.unwrap().discogs, Some(DiscogsValidation::Unvalidated));
}
