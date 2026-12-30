//! One automatic run end to end: a candidate nobody selected acquires a
//! verdict.

use crate::identification::tests::*;
use crate::test_fixtures::PerFolderBarcodeAnalyzer;
use bae_catalogs::test_releases::{mb_release_json, mb_search_json};

/// The whole point of the task: nothing is selected, no view is open, and the
/// candidate still ends up with a stored verdict that is auto-importable.
///
/// The provider answers the disc-ID lookup with exactly one release listing as
/// many tracks as the fixture holds, so every clause of the auto-import check is
/// exercised for real: one match, counts agreeing.
#[tokio::test(flavor = "multi_thread")]
async fn a_candidate_nobody_selected_acquires_a_verdict() {
    let fixture = Fixture::new("acquires-verdict").await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route(
        "/discid/",
        200,
        discid_json("mb-auto-1", "rg-auto-1", &[probed / 2, probed - probed / 2]),
    );
    fixture.provider.route(
        "/release/mb-auto-1?",
        200,
        mb_release_json("mb-auto-1", "rg-auto-1", &[probed / 2, probed - probed / 2]),
    );
    fixture.scan(1).await;

    // Nobody asks: it is identified because it was found.
    fixture.drain_automatic().await;

    let row = fixture.stored_for(&dir).await.expect("a verdict is stored");
    assert_eq!(
        row.candidate_key,
        crate::CandidateKey::folder(&dir),
        "the row names where the candidate was last seen"
    );
    assert_eq!(fixture.judgement_for(&dir).await, (true, None), "one match, counts agreeing");
}

/// A source that answers MusicBrainz's lookup of the fixture's disc with the
/// release `release_id`, and the read of that release, with `lengths`.
fn route_release(host: &bae_util::test_host::FakeHost, release_id: &str, lengths: &[u64]) {
    host.route("/discid/", 200, discid_json(release_id, "rg-mirrored", lengths));
    host.route(
        &format!("/release/{release_id}?"),
        200,
        mb_release_json(release_id, "rg-mirrored", lengths),
    );
    host.route("/release-group/rg-mirrored?", 200, r#"{"id":"rg-mirrored","title":"Album"}"#);
}

/// A folder that the mirror has asks musicbrainz.org nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_of_a_folder_in_the_mirror_asks_musicbrainz_org_nothing() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    route_release(&mirror, "mb-mirrored", &[probed / 2, probed - probed / 2]);
    fixture.scan(1).await;

    fixture.drain_automatic().await;

    assert_eq!(fixture.judgement_for(&dir).await, (true, None), "one match, counts agreeing");
    assert_eq!(fixture.provider.count_containing("/ws/2/"), 0, "{:?}", fixture.provider.requests());
    assert_eq!(mirror.count_containing("/discid/"), 1);
}

/// A folder that the mirror has nothing for by its clues asks musicbrainz.org
/// nothing: its run ends with no match, and its pictures then match it.
#[tokio::test(flavor = "multi_thread")]
async fn a_folder_the_mirror_lacks_asks_no_other_server_and_is_matched_by_its_pictures() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let barcode = bae_types::barcode::with_check_digit("012345670000");
    // Ahead of the routes that lack the rest.
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    mirror.route(&barcode, 200, mb_search_json("mb-pictured", "rg-mirrored"));
    mirror.route("/ws/2/release?query", 200, r#"{"releases":[]}"#);
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.import.register_artwork_analyzer(std::sync::Arc::new(PerFolderBarcodeAnalyzer));
    let dir = fixture.pictured_candidate("Album 0");
    let probed = fixture.probed_total_ms(&dir);
    mirror.route(
        "/release/mb-pictured?",
        200,
        mb_release_json("mb-pictured", "rg-mirrored", &[probed, 0]),
    );
    mirror.route("/release-group/rg-mirrored?", 200, r#"{"id":"rg-mirrored","title":"Album"}"#);
    mirror.route("/ws/2/", 404, r#"{"error":"Not Found"}"#);
    mirror.hold(&barcode);
    fixture.scan(1).await;

    fixture.identification();
    fixture.await_identified_row(&dir).await;
    assert_eq!(fixture.judgement_for(&dir).await, (false, None), "no match before the pictures");
    mirror.wait_for_request(&barcode, 1).await;
    mirror.release();
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        fixture.identification().drained_for_test(),
    )
    .await
    .expect("the queue drains");

    assert_eq!(
        fixture.judgement_for(&dir).await,
        (true, None),
        "the pictures' barcode matches: asked {:?}",
        mirror.requests()
    );
    assert_eq!(fixture.provider.count_containing("/ws/2/"), 0, "{:?}", fixture.provider.requests());
}

/// With the mirrors picked, a run and its check ask musicbrainz.org and
/// discogs.com nothing, though the library holds a Discogs key.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_and_its_check_ask_the_mirrors_alone() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    mirror.route("/ws/2/release?query", 200, r#"{"releases":[]}"#);
    mirror.route("/ws/2/", 404, r#"{"error":"Not Found"}"#);
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.use_discogs().await;
    fixture.import.register_artwork_analyzer(std::sync::Arc::new(PerFolderBarcodeAnalyzer));
    fixture.pictured_candidate("Album 0");
    fixture.scan(1).await;

    fixture.identification();
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        fixture.identification().drained_for_test(),
    )
    .await
    .expect("the queue drains");

    assert!(mirror.count_containing("/database/search") > 0, "{:?}", mirror.requests());
    for path in ["/ws/2/", "/database/", "/releases/", "/masters/"] {
        assert_eq!(fixture.provider.count_containing(path), 0, "{:?}", fixture.provider.requests());
    }
}

/// Picks MusicBrainz's server, as the settings screen's menu does.
async fn pick_musicbrainz_server(fixture: &Fixture, server: bae_catalogs::servers::CatalogServer) {
    let musicbrainz = bae_catalogs::catalog::LookupCatalog::MusicBrainz;
    let another = bae_preferences::PreferencesRow::new(fixture.db.clone())
        .set_catalog_server(
            bae_catalogs::servers::BuildServers::MirrorsAndOfficial,
            musicbrainz,
            server,
        )
        .await
        .unwrap();
    crate::ask_as_picked(&fixture.import, fixture.identification(), musicbrainz, another)
        .await
        .unwrap();
}

/// Picking the server a catalog is already asked at leaves a live run as it is.
#[tokio::test(flavor = "multi_thread")]
async fn picking_the_server_already_picked_leaves_a_live_run() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    route_release(&mirror, "mb-mirrored", &[probed / 2, probed - probed / 2]);
    mirror.hold("/discid/");
    fixture.scan(1).await;
    fixture.identification();
    mirror.wait_for_request("/discid/", 1).await;

    pick_musicbrainz_server(&fixture, bae_catalogs::servers::CatalogServer::Mirror).await;
    mirror.release();
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        fixture.identification().drained_for_test(),
    )
    .await
    .expect("the queue drains");

    assert_eq!(fixture.judgement_for(&dir).await, (true, None), "one match, counts agreeing");
    assert_eq!(mirror.count_containing("/discid/"), 1);
}

/// Picking another server while a run waits on the one picked until now
/// starts the run again on the new one, whose answer is stored.
#[tokio::test(flavor = "multi_thread")]
async fn picking_another_server_starts_a_live_run_again_on_it() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    let lengths = [probed / 2, probed - probed / 2];
    route_release(&mirror, "mb-mirrored", &lengths);
    route_release(&fixture.provider, "mb-official", &lengths);
    mirror.hold("/discid/");
    fixture.scan(1).await;
    fixture.identification();
    mirror.wait_for_request("/discid/", 1).await;

    pick_musicbrainz_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
    // The run that replaces it is one the queue was asked for.
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        fixture.identification().drained_for_test(),
    )
    .await
    .expect("the queue drains");
    mirror.release();

    assert_eq!(fixture.judgement_for(&dir).await, (true, None), "one match, counts agreeing");
    assert_eq!(fixture.provider.count_containing("/discid/"), 1);
    assert_eq!(mirror.count_containing("/release/mb-mirrored?"), 0);
}
