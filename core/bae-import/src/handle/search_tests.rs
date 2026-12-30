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

/// Switches one source of `catalog` off in a build with mirrors, as its switch
/// in Settings does.
async fn switch_off(
    fixture: &Fixture,
    catalog: LookupCatalog,
    service: bae_catalogs::sources::CatalogService,
) {
    bae_preferences::PreferencesRow::new(fixture.db.clone())
        .set_metadata_source_enabled(
            bae_catalogs::sources::BuildSources::MirrorsAndOfficial,
            catalog,
            service,
            false,
        )
        .await
        .unwrap();
}

/// MCP's catalog search asks the next source where the first finds nothing,
/// and says of a catalog with no source switched on that it is off.
#[tokio::test(flavor = "multi_thread")]
async fn mcps_search_asks_the_next_source_and_says_a_catalog_is_off() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    mirror.route("/ws/2/release?query", 200, r#"{"releases":[]}"#);
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.provider.route("/release?", 200, mb_search_json("mb-official", "rg-official"));
    let query = SearchQuery::General { artist: "Artist".to_string(), album: "Album".to_string() };

    let results =
        fixture.import.search_with_status(query.clone(), LookupCatalog::MusicBrainz).await.unwrap();

    assert_eq!(found(&results.groups), ["mb-official"]);

    switch_off(&fixture, LookupCatalog::Discogs, bae_catalogs::sources::CatalogService::Mirror)
        .await;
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

/// Switching musicbrainz.org off while a typed search goes on keeps what the
/// mirror answered.
#[tokio::test(flavor = "multi_thread")]
async fn switching_a_source_off_keeps_what_the_other_source_answered() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    mirror.route("/ws/2/release?query", 200, mb_search_json("mb-mirrored", "rg-mirrored"));
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    // The search goes on while Discogs' part waits.
    mirror.hold("/database/search");
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.scan(1).await;
    search_for(&fixture, &key, "Album").await;
    fixture.await_search_cards(&key, |groups| found(groups) == ["mb-mirrored"]).await;

    let official = bae_catalogs::sources::CatalogService::Official;
    switch_off(&fixture, LookupCatalog::MusicBrainz, official).await;
    crate::stop_asking_metadata_source(
        &fixture.import,
        fixture.identification(),
        LookupCatalog::MusicBrainz,
        official,
    )
    .await
    .unwrap();

    fixture
        .await_search_sources(&key, |parts| {
            matches!(parts.get(&LookupCatalog::MusicBrainz), Some(crate::SourceSearch::Done))
        })
        .await;
    fixture.await_search_cards(&key, |groups| found(groups) == ["mb-mirrored"]).await;
    mirror.release();
}
