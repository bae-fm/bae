//! A typed search's answers landing on the stored search.

use super::*;
use crate::identification::tests::*;
use bae_catalogs::test_releases::{mb_release_json, mb_search_json};
use bae_util::test_channels::HANG_GUARD;

/// A source's answer that cannot be saved is stored as that source's failure,
/// so its row stops searching and Retry asks it again.
#[tokio::test(flavor = "multi_thread")]
async fn an_answer_that_cannot_be_saved_fails_its_source() {
    let fixture = Fixture::new("search-answer-unsaved").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route("/release?", 200, mb_search_json("mb-typed", "rg-typed"));
    fixture.provider.route(
        "/release/mb-typed?",
        200,
        mb_release_json("mb-typed", "rg-typed", &[probed, 0]),
    );
    fixture.scan(1).await;
    crate::tables::ImportTables::fail_search_match_writes_for_test(fixture.temp.path()).await;

    fixture
        .import
        .start_candidate_search(
            key.clone(),
            SearchQuery::General { artist: "Artist".to_string(), album: "Album".to_string() },
        )
        .await
        .unwrap();

    fixture
        .await_search_sources(&key, |parts| {
            parts.iter().any(|(catalog, part)| {
                *catalog == LookupCatalog::MusicBrainz
                    && matches!(part, crate::SourceSearch::Failed(bae_catalogs::Failure::Internal(failure))
                        if failure.detail.contains("the disk is full"))
            })
        })
        .await;
}

/// Returns each row of the typed search's cards as its lead release's ID and
/// whether bae linked the candidate to that row.
fn chosen_rows(groups: &[bae_identify::release_group::ReleaseGroup]) -> Vec<(String, bool)> {
    let mut rows: Vec<(String, bool)> = groups
        .iter()
        .flat_map(bae_identify::release_group::ReleaseGroup::pressings)
        .map(|pressing| (pressing.lead().release_id.clone(), pressing.choice().chosen))
        .collect();
    rows.sort();
    rows
}

/// The typed search's SQL query marks the row that holds the release bae
/// linked the candidate to. The query marks no row before the person picks a
/// release, and marks the picked row after bae stores the link.
#[tokio::test(flavor = "multi_thread")]
async fn the_row_holding_the_linked_release_reads_as_chosen() {
    let fixture = Fixture::new("search-row-chosen").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route(
        "/release?",
        200,
        r#"{"releases":[
            {"id":"mb-picked","title":"Album","artist-credit":[{"name":"Artist"}],
             "release-group":{"id":"rg-typed"},"label-info":[]},
            {"id":"mb-other","title":"Album","artist-credit":[{"name":"Artist"}],
             "release-group":{"id":"rg-typed"},"label-info":[]}]}"#
            .to_string(),
    );
    fixture.provider.route(
        "/release/mb-picked?",
        200,
        mb_release_json("mb-picked", "rg-typed", &[probed, 0]),
    );
    fixture.scan(1).await;

    fixture
        .import
        .start_candidate_search(
            key.clone(),
            SearchQuery::General { artist: "Artist".to_string(), album: "Album".to_string() },
        )
        .await
        .unwrap();
    let rows =
        |picked: bool| vec![("mb-other".to_string(), false), ("mb-picked".to_string(), picked)];
    fixture.await_search_cards(&key, |groups| chosen_rows(groups) == rows(false)).await;

    fixture
        .import
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    LookupCatalog::MusicBrainz,
                    "mb-picked".to_string(),
                ),
                partners: vec![],
            },
            crate::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
    fixture.await_search_cards(&key, |groups| chosen_rows(groups) == rows(true)).await;
}

/// Starts a typed search of `key` for `album`.
async fn search_for(fixture: &Fixture, key: &crate::CandidateKey, album: &str) {
    fixture
        .import
        .start_candidate_search(
            key.clone(),
            SearchQuery::General { artist: "Artist".to_string(), album: album.to_string() },
        )
        .await
        .unwrap();
}

/// A fixture with one candidate whose typed searches the catalog holds
/// unanswered.
async fn held_search(name: &str) -> (Fixture, crate::CandidateKey) {
    let fixture = Fixture::new(name).await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.provider.route("/release?", 200, mb_search_json("mb-typed", "rg-typed"));
    fixture.scan(1).await;
    fixture.provider.hold("/release?");
    (fixture, crate::CandidateKey::folder(&dir))
}

/// A stop of the import service waits for no catalog's answer to a typed
/// search: it cancels the lookups under way, and each is gone when it returns.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_cancels_a_typed_searchs_lookups() {
    let (fixture, key) = held_search("search-stop").await;
    search_for(&fixture, &key, "Album").await;
    fixture.provider.wait_for_request("/release?", 1).await;

    let stopping = fixture.import.clone();
    bae_util::test_spawn::on_blocking_pool(move || stopping.stop_and_join()).await;

    fixture.provider.wait_for_abandoned("/release?", 1).await;
}

/// A search that replaces another cancels the other's lookups.
#[tokio::test(flavor = "multi_thread")]
async fn a_search_that_replaces_another_cancels_its_lookups() {
    let (fixture, key) = held_search("search-replaced").await;
    search_for(&fixture, &key, "Album").await;
    fixture.provider.wait_for_request("/release?", 1).await;

    search_for(&fixture, &key, "Other Album").await;

    fixture.provider.wait_for_abandoned("/release?", 1).await;
    fixture.provider.release();
}

/// A stop cancels the service's work before it waits for its threads: a typed
/// search's lookups are given up while a folder scan under way, which the
/// folder watcher's stop waits for, still holds the stop.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_cancels_lookups_before_it_waits_for_a_scan() {
    let (fixture, key) = held_search("search-stop-first").await;
    search_for(&fixture, &key, "Album").await;
    fixture.provider.wait_for_request("/release?", 1).await;
    let commit = fixture.import.services.folder_state_commit.lock("hold for a test").await;
    let scanning = bae_util::test_spawn::task({
        let import = fixture.import.clone();
        let root = fixture.root.to_path_buf();
        async move { import.refresh_watched_folder(root).await }
    });
    let waits = fixture.import.services.folder_state_commit.waiting_reaches(1);
    tokio::time::timeout(HANG_GUARD, waits).await.expect("the scan waits for the commit lock");

    let stopping = fixture.import.clone();
    let stopped = bae_util::test_spawn::task(async move {
        bae_util::test_spawn::on_blocking_pool(move || stopping.stop_and_join()).await;
    });

    fixture.provider.wait_for_abandoned("/release?", 1).await;
    assert!(!stopped.is_finished(), "the stop returned while a scan was under way");
    drop(commit);
    tokio::time::timeout(HANG_GUARD, stopped).await.expect("the stop ends").unwrap();
    assert!(scanning.await.unwrap().is_err(), "the scan under way is cancelled");
}

/// While the servers turn everyone away, the candidate's pane says
/// MusicBrainz is busy over its typed search, and stops saying it once
/// MusicBrainz answers.
#[tokio::test(flavor = "multi_thread")]
async fn a_typed_search_says_musicbrainz_is_busy_until_it_answers() {
    /// The request for the releases a typed search asks MusicBrainz for.
    const SEARCH: &str = "/release?";
    let fixture = Fixture::new("search-musicbrainz-busy").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.provider.reroute_with_headers(
        SEARCH,
        503,
        "x-ratelimit-zone: global\r\nretry-after: 1\r\n",
    );
    fixture.provider.hold(SEARCH);
    fixture.scan(1).await;
    let mut pane = fixture.import.services.tables.subscribe_candidate_runtime(&key);
    search_for(&fixture, &key, "Album").await;

    // The first refusal begins the row, and the second goes on with it.
    fixture.provider.wait_for_request(SEARCH, 1).await;
    fixture.provider.let_one_through();
    fixture.provider.wait_for_request(SEARCH, 2).await;
    live_until(&mut pane, |view| view.musicbrainz_busy).await;

    fixture.provider.reroute(SEARCH, 200, r#"{"releases":[]}"#.to_string());
    fixture.provider.let_one_through();
    fixture.provider.wait_for_request(SEARCH, 3).await;
    fixture.provider.release();
    live_until(&mut pane, |view| !view.musicbrainz_busy).await;
    assert!(fixture.bugs.reports().is_empty(), "{:?}", fixture.bugs.reports());
}

/// The releases of the cards, each by its ID.
fn found(groups: &[bae_identify::release_group::ReleaseGroup]) -> Vec<String> {
    chosen_rows(groups).into_iter().map(|(release_id, _)| release_id).collect()
}

/// MCP's catalog search asks the server picked and no other, and its empty
/// answer is the answer.
#[tokio::test(flavor = "multi_thread")]
async fn mcps_search_asks_the_picked_server_alone() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    mirror.route("/ws/2/release?query", 200, r#"{"releases":[]}"#);
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.provider.route("/release?", 200, mb_search_json("mb-official", "rg-official"));
    let query = SearchQuery::General { artist: "Artist".to_string(), album: "Album".to_string() };

    let results =
        fixture.import.search_with_status(query, LookupCatalog::MusicBrainz).await.unwrap();

    assert!(results.groups.is_empty(), "{:?}", found(&results.groups));
    assert!(fixture.provider.requests().is_empty(), "{:?}", fixture.provider.requests());
}

/// MCP's catalog search says of a catalog that is switched off that it is.
#[tokio::test(flavor = "multi_thread")]
async fn mcps_search_says_a_catalog_is_off() {
    let fixture = Fixture::new("search-switched-off").await;
    bae_preferences::PreferencesRow::new(fixture.db.clone())
        .set_catalog_enabled(
            bae_catalogs::servers::BuildServers::Official,
            LookupCatalog::Discogs,
            false,
        )
        .await
        .unwrap();
    let query = SearchQuery::General { artist: "Artist".to_string(), album: "Album".to_string() };

    let refused = fixture.import.search_with_status(query, LookupCatalog::Discogs).await;

    assert!(
        matches!(
            refused,
            Err(crate::ImportError::Catalog(bae_catalogs::CatalogError::SwitchedOff { .. }))
        ),
        "{:?}",
        refused.map(|results| found(&results.groups))
    );
}

/// Picking another server while a typed search waits on the one picked until
/// now asks the new one.
#[tokio::test(flavor = "multi_thread")]
async fn picking_another_server_asks_a_live_search_again_on_it() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    mirror.route("/ws/2/release?query", 200, mb_search_json("mb-mirrored", "rg-mirrored"));
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    mirror.hold("/ws/2/release?query");
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.set_identify_automatically(false).await;
    fixture.provider.route("/release?", 200, mb_search_json("mb-official", "rg-official"));
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.scan(1).await;
    search_for(&fixture, &key, "Album").await;
    mirror.wait_for_request("/ws/2/release?query", 1).await;

    bae_preferences::PreferencesRow::new(fixture.db.clone())
        .set_catalog_server(
            bae_catalogs::servers::BuildServers::MirrorsAndOfficial,
            LookupCatalog::MusicBrainz,
            bae_catalogs::servers::CatalogServer::Official,
        )
        .await
        .unwrap();
    crate::ask_as_now_picked(&fixture.import, fixture.identification(), LookupCatalog::MusicBrainz)
        .await
        .unwrap();

    fixture.await_search_cards(&key, |groups| found(groups) == ["mb-official"]).await;
    mirror.release();
}

/// Wait until MusicBrainz's part of `key`'s typed search satisfies `wanted`.
async fn await_musicbrainz(
    fixture: &Fixture,
    key: &crate::CandidateKey,
    wanted: impl Fn(&crate::SourceSearch) -> bool,
) {
    let part = |parts: &std::collections::BTreeMap<_, _>| {
        parts.get(&LookupCatalog::MusicBrainz).is_some_and(&wanted)
    };
    fixture.await_search_sources(key, part).await;
}

/// While the store takes neither an answer nor its failure, its source goes on
/// searching, which Retry leaves alone. It fails once the store works, and Retry
/// asks it again.
#[tokio::test(flavor = "multi_thread")]
async fn an_answer_refused_twice_fails_its_source_once_the_store_works() {
    let (fixture, key) = held_search("search-end-refused").await;
    fixture.provider.release();
    let directory = fixture.temp.path();
    crate::tables::ImportTables::refuse_search_ends_for_test(directory).await;
    search_for(&fixture, &key, "Album").await;
    fixture.bugs.reported_about("search as failed: ").await;
    await_musicbrainz(&fixture, &key, |part| matches!(part, crate::SourceSearch::Searching)).await;
    let retried = fixture.import.services.tables.retry_candidate_search(&key).await.unwrap();
    assert!(retried.is_none(), "no source failed: {retried:?}");

    crate::tables::ImportTables::take_search_ends_for_test(directory).await;
    await_musicbrainz(&fixture, &key, |part| matches!(part, crate::SourceSearch::Failed(_))).await;

    fixture.import.retry_candidate_search(key.clone()).await.unwrap();
    fixture.await_search_cards(&key, |groups| found(groups) == ["mb-typed"]).await;
}

/// A catalog that could not be switched off, because the store refused it, goes
/// on answering the searches that ask it.
#[tokio::test(flavor = "multi_thread")]
async fn a_catalog_whose_switch_off_failed_still_answers() {
    let (fixture, key) = held_search("search-switch-refused").await;
    fixture.use_discogs().await;
    fixture.provider.route("/database/search", 200, r#"{"results":[]}"#);
    search_for(&fixture, &key, "Album").await;
    fixture.provider.wait_for_request("/release?", 1).await;
    bae_preferences::PreferencesRow::new(fixture.db.clone())
        .set_catalog_enabled(
            bae_catalogs::servers::BuildServers::MirrorsAndOfficial,
            LookupCatalog::MusicBrainz,
            false,
        )
        .await
        .unwrap();
    let directory = fixture.temp.path();
    crate::tables::ImportTables::refuse_search_ends_for_test(directory).await;
    fixture.import.stop_asking_source(LookupCatalog::MusicBrainz).await.unwrap_err();
    crate::tables::ImportTables::take_search_ends_for_test(directory).await;

    fixture.provider.release();
    fixture.await_search_cards(&key, |groups| found(groups) == ["mb-typed"]).await;
}

/// Switching a catalog off gives up the lookups of the searches whose parts it
/// closed. A search that was stored after that, by a start that read the catalog
/// as on, still says that it searches, and its lookup goes on.
#[test]
fn a_switch_off_gives_up_the_lookups_of_the_parts_it_closed_alone() {
    let lookups = SearchLookups::new();
    let catalog = LookupCatalog::MusicBrainz;
    let start = |name: &str, run: SearchRun| {
        let key = crate::CandidateKey::test(name);
        lookups.start(&key, run, catalog, CancellationToken::new).expect("no newer search").stop
    };
    let (closed, later) = (SearchRun::of(1), SearchRun::of(2));
    let (closed_lookup, later_lookup) = (start("Album", closed), start("Other", later));

    lookups.give_up(&[closed], catalog);

    assert!(closed_lookup.is_cancelled());
    assert!(!later_lookup.is_cancelled());
}
