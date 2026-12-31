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

/// With the mirrors picked, bae asks nothing that takes the stored Discogs
/// key, so a keyring that cannot be read fails neither a search of Discogs, a
/// person's download nor a list of theirs.
#[tokio::test(flavor = "multi_thread")]
async fn the_mirrors_are_asked_with_no_read_of_the_keyring() {
    use bae_catalogs::artist_lists::ArtistList;
    use bae_catalogs::catalog::LookupCatalog;
    use bae_catalogs::discogs::client::Discogs;
    use bae_catalogs::musicbrainz::MusicBrainz;
    use bae_preferences::DiscogsValidation;
    const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";

    let host = bae_util::test_host::FakeHost::start().await;
    host.route(
        "/artists/4242/releases",
        200,
        r#"{"pagination":{"pages":1,"items":0},"releases":[]}"#,
    );
    host.route("/artists/4242", 200, r#"{"id":4242,"name":"Person Name","profile":"A profile."}"#);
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
    let http = bae_util::http::Http::for_test().serve("mirror.test", host.base_url());
    let providers = bae_catalogs::fake_catalogs::FakeCatalogs::over(http.clone())
        .providers()
        .with_test_mirrors(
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
    bae_records::test_fixtures::library::RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .catalog_ids(PERSON, Some("4242"), None)
        .write(library.records())
        .await;
    let catalogs = library.catalogs();
    catalogs.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();

    installation.fail_next_keychain_operation();

    catalogs.search_session(LookupCatalog::Discogs).await.expect("the mirror needs no key");
    let downloads = library.start_person_downloads().await;
    let _page = downloads.open_person_page(PERSON);
    // Opening the page only tells the workers, whose queues read empty until
    // they have queued: the person's document and their list show that each did.
    host.wait_for_request("/artists/4242", 2).await;
    library.records().people_downloaded_for_test().await;
    library.records().artist_lists_until_for_test(|lists| lists.is_empty()).await;
    downloads.close().await;

    let texts = bae_records::test_fixtures::person_fills::texts_of(library.store(), PERSON).await;
    let bios: Vec<_> = texts.into_iter().filter_map(|text| text.bio.map(|bio| bio.text)).collect();
    assert_eq!(bios, ["A profile."]);
    assert_eq!(host.count_containing("/artists/4242/releases"), 1);
    assert!(library.records().listed_titles_for_test(ArtistList::Discogs).await.is_empty());
    // The keyring's failure still waits for its operation: nothing read the key.
    assert!(catalogs.stored_discogs_key().await.is_err());
}
