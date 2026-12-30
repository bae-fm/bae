//! A Discogs key's check, which reads and writes the preferences row.

use crate::manager::tests::*;

/// Revalidation surfaces the config-says-stored/keyring-empty mismatch as an
/// error, not a swallowed warning — the one torn state our writes can't produce
/// but external tampering can.
#[tokio::test]
async fn revalidate_errors_when_config_claims_a_key_the_keyring_lacks() {
    use bae_catalogs::servers::BuildServers;
    use bae_preferences::DiscogsValidation;

    let (test, _temp_dir) = setup_test_manager().await;

    // Config claims an Unvalidated key; the keyring has none — the torn state.
    test.library
        .preferences()
        .edit(|prefs| {
            prefs.record_discogs_key(BuildServers::Official, DiscogsValidation::Unvalidated);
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

/// With the mirror of Discogs picked, a search of Discogs needs no key, so a
/// keyring that cannot be read does not fail it. discogs.com's own services
/// read the key whatever is picked.
#[tokio::test(flavor = "multi_thread")]
async fn a_search_of_the_discogs_mirror_reads_no_keyring() {
    use bae_catalogs::catalog::LookupCatalog;
    use bae_catalogs::discogs::client::Discogs;
    use bae_catalogs::musicbrainz::MusicBrainz;
    use bae_preferences::DiscogsValidation;

    let tmp = bae_util::test_files::TestFolder::new();
    let app_dir = bae_app_dir::AppDir::under_home(tmp.path()).unwrap();
    let sources = bae_store::TestSources::system();
    let installation = sources.installation(app_dir.coven_app_dir());
    let handle = crate::create_library(
        sources.builder(&installation),
        bae_store::EnteredName::parse("Test Library").unwrap(),
        bae_store::EnteredName::parse(bae_store::test_devices::TEST_CREATOR).unwrap(),
        "Test Device",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .expect("create fresh test store");
    let http = bae_util::http::Http::for_test();
    let providers =
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers().with_test_mirrors(
            std::sync::Arc::new(MusicBrainz::mirror_for_test(http.clone(), "https://mirror.test")),
            std::sync::Arc::new(Discogs::mirror_for_test(http.clone(), "https://mirror.test")),
        );
    let library = crate::test_libraries::test_library_from_handle(
        handle,
        tmp.path(),
        providers,
        http,
        &sources,
    )
    .await;
    let catalogs = library.catalogs();
    catalogs.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();

    installation.fail_next_keychain_operation();

    catalogs.search_session(LookupCatalog::Discogs).await.expect("the mirror needs no key");
    assert!(catalogs.session().await.is_err(), "discogs.com's own services read the key");
}
