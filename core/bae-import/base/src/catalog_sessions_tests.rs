use super::*;
use bae_catalogs::musicbrainz::DiscogsPage;
use bae_catalogs::servers::{BuildServers, CatalogServer};
use bae_util::test_files::TestFolder;

/// Sessions over a fresh library whose keyring is in memory, asking
/// providers that reach nothing.
pub(crate) async fn test_sessions() -> (CatalogSessions, Store, TestFolder) {
    crate::test_fixtures::test_sessions_over(crate::test_fixtures::BASE_TEST_SCHEMA).await
}

async fn stored_validation(db: &Store) -> Option<DiscogsValidation> {
    bae_preferences::preferences(db).await.unwrap().discogs
}

async fn asks_discogs(sessions: &CatalogSessions) -> bool {
    sessions.session_for(None).await.unwrap().asked().contains(&LookupCatalog::Discogs)
}

/// Record what Discogs said of the stored key, as a check of it does.
async fn record_validation(db: &Store, validation: DiscogsValidation) {
    bae_preferences::PreferencesRow::new(db.clone())
        .edit(move |prefs| {
            prefs.record_discogs_key(BuildServers::Official, validation);
            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn discogs_is_not_asked_with_a_rejected_key() {
    let (sessions, db, _temp_dir) = test_sessions().await;
    sessions
        .store_discogs_key("f7228aaf-52b3-40ea-8526-a7e8aa0bf5da", DiscogsValidation::Valid)
        .await
        .unwrap();

    assert!(asks_discogs(&sessions).await, "a Valid key is served");

    record_validation(&db, DiscogsValidation::Unvalidated).await;
    assert!(asks_discogs(&sessions).await, "an Unvalidated key is served optimistically");

    record_validation(&db, DiscogsValidation::Rejected).await;
    assert!(!asks_discogs(&sessions).await, "a Rejected key is withheld");
}

/// A catalog the person switched off is not one a session asks, whatever key
/// the library holds; switching it back on asks it again.
#[tokio::test]
async fn a_switched_off_catalog_is_not_asked() {
    let (sessions, db, _temp_dir) = test_sessions().await;
    sessions.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();
    let preferences = bae_preferences::PreferencesRow::new(db.clone());
    let switch = |catalog, enabled| {
        preferences.set_catalog_enabled(BuildServers::Official, catalog, enabled)
    };

    switch(LookupCatalog::Discogs, false).await.unwrap();
    assert_eq!(sessions.session_for(None).await.unwrap().asked(), [LookupCatalog::MusicBrainz]);

    // Switching Discogs off cleared the key's state.
    switch(LookupCatalog::Discogs, true).await.unwrap();
    sessions.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();
    switch(LookupCatalog::MusicBrainz, false).await.unwrap();
    assert_eq!(sessions.session_for(None).await.unwrap().asked(), [LookupCatalog::Discogs]);
}

/// A key present in the keyring but absent from the preferences (the residue a
/// torn write or external keyring tampering can leave) is not served: a usable
/// key requires both stores to agree it exists.
#[tokio::test]
async fn discogs_is_not_asked_with_a_key_the_preferences_do_not_claim() {
    let (sessions, db, _temp_dir) = test_sessions().await;

    db.set_host_secret(DISCOGS_API_KEY, "orphan-key").unwrap();

    assert_eq!(stored_validation(&db).await, None);
    assert!(!asks_discogs(&sessions).await, "a keyring key with no preference is not served");
}

/// Storing and clearing the key move both durable stores together.
#[tokio::test]
async fn storing_and_clearing_the_key_move_both_stores() {
    let (sessions, db, _temp_dir) = test_sessions().await;

    sessions.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));
    assert_eq!(db.host_secret(DISCOGS_API_KEY).unwrap().as_deref(), Some("the-key"),);
    assert!(asks_discogs(&sessions).await);

    sessions.clear_discogs_key().await.unwrap();
    assert_eq!(stored_validation(&db).await, None);
    assert_eq!(db.host_secret(DISCOGS_API_KEY).unwrap(), None);
    assert!(!asks_discogs(&sessions).await);
}

#[tokio::test]
async fn discogs_validation_signals_confirm_and_reject() {
    let (_sessions, db, _temp_dir) = test_sessions().await;
    // A success confirms a stored Unvalidated key.
    record_validation(&db, DiscogsValidation::Unvalidated).await;
    record_discogs_validation_signal(
        &bae_preferences::PreferencesRow::new(db.clone()),
        DiscogsKeySignal::Accepted,
    )
    .await
    .unwrap();
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));

    // A 401 rejects, from any prior state.
    record_discogs_validation_signal(
        &bae_preferences::PreferencesRow::new(db.clone()),
        DiscogsKeySignal::Rejected,
    )
    .await
    .unwrap();
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Rejected));

    // A success does NOT flip an already-Rejected key back to Valid.
    record_discogs_validation_signal(
        &bae_preferences::PreferencesRow::new(db.clone()),
        DiscogsKeySignal::Accepted,
    )
    .await
    .unwrap();
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Rejected));

    // A success while already Valid is a no-op (only Unvalidated -> Valid).
    record_validation(&db, DiscogsValidation::Valid).await;
    record_discogs_validation_signal(
        &bae_preferences::PreferencesRow::new(db.clone()),
        DiscogsKeySignal::Accepted,
    )
    .await
    .unwrap();
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));
}

/// Sessions over a fresh library of a build with mirrors, whose mirrors and
/// discogs.com `host` stands in for.
async fn mirrored_sessions_over(
    host: &bae_util::test_host::FakeHost,
) -> (CatalogSessions, Store, TestFolder) {
    const MIRROR: &str = "https://mirror.test";
    let http = bae_util::http::Http::for_test()
        .serve("api.discogs.com", host.base_url())
        .serve("mirror.test", host.base_url());
    let providers = providers_over(http.clone()).with_test_mirrors(
        Arc::new(bae_catalogs::musicbrainz::MusicBrainz::mirror_for_test(http.clone(), MIRROR)),
        Arc::new(bae_catalogs::discogs::client::Discogs::mirror_for_test(http, MIRROR)),
    );
    sessions_with(providers, Arc::default()).await
}

/// Pick the server Discogs is asked at, in a build with mirrors.
async fn pick_discogs_server(db: &Store, server: CatalogServer) {
    bae_preferences::PreferencesRow::new(db.clone())
        .set_catalog_server(BuildServers::MirrorsAndOfficial, LookupCatalog::Discogs, server)
        .await
        .unwrap();
}

/// Sessions over a fresh library asking a Discogs that `host` stands in for,
/// reporting bugs to `bugs`.
async fn sessions_over(
    host: &bae_util::test_host::FakeHost,
    bugs: Arc<bae_diagnostics::RecordingBugReporter>,
) -> (CatalogSessions, Store, TestFolder) {
    let http = bae_util::http::Http::for_test().serve("api.discogs.com", host.base_url());
    sessions_with(providers_over(http), bugs).await
}

/// Providers of a build with no mirrors, asking over `http`.
fn providers_over(http: bae_util::http::Http) -> Providers {
    Providers::for_test(
        http.clone(),
        Arc::new(bae_catalogs::musicbrainz::MusicBrainz::for_test(http.clone())),
        Arc::new(bae_catalogs::discogs::client::Discogs::new(
            http.clone(),
            bae_diagnostics::Diagnostics::noop(),
        )),
        Arc::new(bae_catalogs::wikidata::Wikidata::for_test(http)),
    )
}

/// Sessions over a fresh library asking `providers`, reporting bugs to `bugs`.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn sessions_with(
    providers: Providers,
    bugs: Arc<bae_diagnostics::RecordingBugReporter>,
) -> (CatalogSessions, Store, TestFolder) {
    let temp_dir = TestFolder::new();
    let db = Store::new_test(
        crate::test_fixtures::BASE_TEST_SCHEMA,
        temp_dir.path(),
        Arc::new(coven::SystemClock),
    )
    .await;
    let sessions = CatalogSessions::new(
        providers,
        db.clone(),
        bae_preferences::PreferencesRow::new(db.clone()),
        Diagnostics::noop().reporting_bugs_to(bugs),
        tokio::runtime::Handle::current(),
    );
    (sessions, db, temp_dir)
}

/// With the mirror of Discogs picked, checking a key Discogs has not
/// confirmed asks nothing: a mirror takes no key, and discogs.com is not
/// asked. Picking discogs.com lets the check run.
#[tokio::test(flavor = "multi_thread")]
async fn a_recheck_asks_nothing_while_the_mirror_is_picked() {
    let host = bae_util::test_host::FakeHost::start().await;
    host.route("/database/search", 200, r#"{"results":[]}"#);
    let (sessions, db, _temp_dir) = mirrored_sessions_over(&host).await;
    sessions.store_discogs_key("the-key", DiscogsValidation::Unvalidated).await.unwrap();

    assert!(sessions.revalidate_discogs_key().await.unwrap().is_none());
    assert!(host.requests().is_empty(), "{:?}", host.requests());

    pick_discogs_server(&db, CatalogServer::Official).await;

    let check = sessions.revalidate_discogs_key().await.unwrap();
    assert!(matches!(check, Some(DiscogsCheck::Valid)), "{check:?}");
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));
}

/// Picking the mirror keeps the key and its state, and picking discogs.com
/// again asks with it.
#[tokio::test]
async fn the_key_survives_a_change_to_the_mirror_and_back() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = mirrored_sessions_over(&host).await;
    pick_discogs_server(&db, CatalogServer::Official).await;
    sessions.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();
    let asked_at = || async { sessions.asked_now().await.unwrap().of(LookupCatalog::Discogs) };

    pick_discogs_server(&db, CatalogServer::Mirror).await;
    assert_eq!(asked_at().await, Some(CatalogServer::Mirror));
    assert_eq!(db.host_secret(DISCOGS_API_KEY).unwrap().as_deref(), Some("the-key"));
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));

    pick_discogs_server(&db, CatalogServer::Official).await;
    assert_eq!(asked_at().await, Some(CatalogServer::Official));
}

/// A save still running when the person picks the mirror stores the key, and
/// leaves the mirror picked.
#[tokio::test(flavor = "multi_thread")]
async fn a_save_that_ends_after_the_mirror_was_picked_leaves_it_picked() {
    let host = bae_util::test_host::FakeHost::start().await;
    host.route("/database/search", 200, r#"{"results":[]}"#);
    host.hold("/database/search");
    let (sessions, db, _temp_dir) = mirrored_sessions_over(&host).await;
    pick_discogs_server(&db, CatalogServer::Official).await;

    let saving = {
        let sessions = sessions.clone();
        bae_util::test_spawn::task(async move { sessions.save_discogs_key("the-key").await })
    };
    host.wait_for_request("/database/search", 1).await;
    pick_discogs_server(&db, CatalogServer::Mirror).await;
    host.release();
    saving.await.unwrap().unwrap();

    let stored = bae_preferences::preferences(&db).await.unwrap();
    assert_eq!(stored.identification.catalogs.discogs, Some(bae_preferences::ServerChoice::Mirror));
    assert_eq!(stored.discogs, Some(DiscogsValidation::Valid));
    assert_eq!(db.host_secret(DISCOGS_API_KEY).unwrap().as_deref(), Some("the-key"));
}

const REJECTED: &str = r#"{"message": "Invalid consumer token."}"#;

/// A check of the stored key that Discogs answers after the key was replaced
/// is no answer about the new key: the new key keeps what its own store
/// recorded.
#[tokio::test(flavor = "multi_thread")]
async fn a_revalidation_answered_after_the_key_changed_leaves_the_new_key_alone() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = sessions_over(&host, Arc::default()).await;
    sessions.store_discogs_key("old-key", DiscogsValidation::Unvalidated).await.unwrap();
    host.route("/database/search", 401, REJECTED);
    host.hold("/database/search");

    let revalidating = {
        let sessions = sessions.clone();
        bae_util::test_spawn::task(async move { sessions.revalidate_discogs_key().await })
    };
    host.wait_for_request("/database/search", 1).await;
    sessions.store_discogs_key("new-key", DiscogsValidation::Valid).await.unwrap();
    host.release();

    let check = revalidating.await.unwrap().unwrap();
    assert!(matches!(check, Some(DiscogsCheck::Rejected)), "{check:?}");
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));
}

/// Discogs answering a submitted key with something that is no verdict on it
/// stores nothing: whoever submitted it is told and submits it again.
#[tokio::test(flavor = "multi_thread")]
async fn a_key_discogs_gives_no_verdict_on_is_not_stored() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = sessions_over(&host, Arc::default()).await;
    host.route("/database/search", 400, "{}");

    let error = sessions.save_discogs_key("the-key").await.unwrap_err();

    assert!(matches!(error, DiscogsKeyError::NoVerdict(_)), "{error}");
    assert_eq!(stored_validation(&db).await, None);
    assert_eq!(sessions.stored_discogs_key().await.unwrap(), None);
}

/// A submitted key Discogs turns down is not stored either, and says so.
#[tokio::test(flavor = "multi_thread")]
async fn a_key_discogs_rejects_is_not_stored() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = sessions_over(&host, Arc::default()).await;
    host.route("/database/search", 401, REJECTED);

    let check = sessions.save_discogs_key("the-key").await.unwrap();

    assert!(matches!(check, DiscogsCheck::Rejected), "{check:?}");
    assert_eq!(stored_validation(&db).await, None);
}

/// A re-check Discogs gives no verdict on fails and leaves the stored key
/// unvalidated.
#[tokio::test(flavor = "multi_thread")]
async fn a_recheck_with_no_verdict_fails_and_leaves_the_key_unvalidated() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = sessions_over(&host, Arc::default()).await;
    sessions.store_discogs_key("the-key", DiscogsValidation::Unvalidated).await.unwrap();
    host.route("/database/search", 400, "{}");

    let error = sessions.revalidate_discogs_key().await.unwrap_err();

    assert!(matches!(error, DiscogsKeyError::NoVerdict(_)), "{error}");
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Unvalidated));
}

/// What a call made with a replaced key proves is recorded nowhere: a 401 a
/// client of the old key hears after the key changed leaves the new key as
/// its store recorded it.
#[tokio::test(flavor = "multi_thread")]
async fn a_signal_about_a_replaced_key_leaves_the_new_key_alone() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = sessions_over(&host, Arc::default()).await;
    sessions.store_discogs_key("old-key", DiscogsValidation::Valid).await.unwrap();
    let old = sessions.session_for(None).await.unwrap();
    sessions.store_discogs_key("new-key", DiscogsValidation::Valid).await.unwrap();
    host.route("/masters/", 401, REJECTED);

    old.discogs_pictures(&DiscogsPage::Master("909".to_string()), CallClass::REQUESTED)
        .await
        .unwrap_err();
    sessions.wait_for_writes().await;

    assert_eq!(host.count_containing("/masters/"), 1, "the old client asked");
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Valid));
}

/// A call's signal is recorded with no caller waiting on it, so a write of
/// it that fails is reported as a bug.
#[tokio::test(flavor = "multi_thread")]
async fn a_signal_that_cannot_be_recorded_is_reported() {
    let host = bae_util::test_host::FakeHost::start().await;
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let (sessions, _database, temp_dir) = sessions_over(&host, bugs.clone()).await;
    sessions.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();
    let session = sessions.session_for(None).await.unwrap();
    host.route("/masters/", 401, REJECTED);
    let directory = temp_dir.path().to_path_buf();
    bae_util::test_spawn::on_blocking_pool(move || {
        bae_preferences::fail_preferences_writes_for_test(&directory)
    })
    .await;

    session
        .discogs_pictures(&DiscogsPage::Master("909".to_string()), CallClass::REQUESTED)
        .await
        .unwrap_err();
    sessions.wait_for_writes().await;

    let reports = bugs.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].0, "record a Discogs validation signal");
}

/// Closing the library waits for a signal write in flight, so the store does
/// not close under it. The write waits here for the key's lock, which the
/// test holds, and the wait does not end before the write does.
#[tokio::test(flavor = "multi_thread")]
async fn waiting_for_writes_waits_for_a_write_in_flight() {
    let host = bae_util::test_host::FakeHost::start().await;
    let (sessions, db, _temp_dir) = sessions_over(&host, Arc::default()).await;
    sessions.store_discogs_key("the-key", DiscogsValidation::Valid).await.unwrap();
    let session = sessions.session_for(None).await.unwrap();
    host.route("/masters/", 401, REJECTED);

    let held = sessions.discogs.lock().await;
    session
        .discogs_pictures(&DiscogsPage::Master("909".to_string()), CallClass::REQUESTED)
        .await
        .unwrap_err();
    // Its first poll takes the writes in flight and waits on them; the write
    // can't end while the test holds the key's lock.
    let mut waiting = std::pin::pin!(sessions.wait_for_writes());
    let first = std::future::poll_fn(|cx| {
        std::task::Poll::Ready(std::future::Future::poll(waiting.as_mut(), cx))
    })
    .await;
    assert!(first.is_pending(), "the write is still waiting for the key's lock");

    drop(held);
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, waiting)
        .await
        .expect("the wait ends once the write has");
    assert_eq!(stored_validation(&db).await, Some(DiscogsValidation::Rejected));
}
