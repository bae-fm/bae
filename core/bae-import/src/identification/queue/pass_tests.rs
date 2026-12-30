//! The queue's places and a run's two passes: a run in its first pass holds a
//! place, and a run in its second pass, which only asks sources, holds none.

use super::tests::assert_not_identifying;
use super::*;
use crate::identification::musicbrainz_wait_tests::await_row;
use crate::identification::tests::*;
use crate::test_fixtures::PerFolderBarcodeAnalyzer;
use bae_catalogs::test_releases::{mb_release_json, mb_search_json};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use std::path::PathBuf;
use std::sync::Arc;

/// The releases that a MusicBrainz source has for a barcode or for a title.
const SEARCH: &str = "/release?";

/// What a barcode search's request carries, at either source.
const BARCODE_SEARCH: &str = "query=barcode";

const NO_RELEASES: &str = r#"{"releases":[]}"#;

/// The barcode that [`PerFolderBarcodeAnalyzer`] reads off the pictures of the
/// folder `Album {index}`.
fn barcode_of(index: usize) -> String {
    bae_types::barcode::with_check_digit(&format!("01234567{index:04}"))
}

/// `count` folders named `Album {index}`, each with a barcode of its own, and
/// none identified until a person asks.
async fn folders(fixture: &Fixture, count: usize) -> Vec<PathBuf> {
    fixture.import.register_artwork_analyzer(Arc::new(PerFolderBarcodeAnalyzer));
    let dirs: Vec<PathBuf> = (0..count)
        .map(|index| {
            let dir = fixture.barcode_candidate(&format!("Album {index}"));
            fixture.temp.write(dir.join(format!("notes-{index}.txt")), format!("{index}"));
            dir
        })
        .collect();
    fixture.set_identify_automatically(false).await;
    fixture.scan(count).await;
    dirs
}

/// Answer every search and page asked of `mirror` as one that lacks the
/// release does.
fn mirror_lacks_the_rest(mirror: &FakeHost) {
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    mirror.route("/ws/2/release?query", 200, NO_RELEASES);
    mirror.route("/ws/2/", 404, r#"{"error":"Not Found"}"#);
}

/// Give `host` the release `release_id` with its group and its read.
fn route_release(fixture: &Fixture, host: &FakeHost, dir: &std::path::Path, release_id: &str) {
    let probed = fixture.probed_total_ms(dir);
    let group_id = format!("{release_id}-group");
    host.route(
        &format!("/release/{release_id}?"),
        200,
        mb_release_json(release_id, &group_id, &[probed, 0]),
    );
    host.route(
        &format!("/release-group/{group_id}?"),
        200,
        serde_json::json!({ "id": group_id, "title": "Album" }).to_string(),
    );
}

/// Ask to identify each of `dirs`, in order, and wait until the queue has
/// started what it has places for.
async fn identify(fixture: &Fixture, dirs: &[PathBuf]) {
    for dir in dirs {
        fixture.start_explicit_lookup(dir);
    }
    tokio::time::timeout(HANG_GUARD, fixture.identification().commands_taken_for_test())
        .await
        .expect("the queue takes the requests");
}

async fn assert_status(fixture: &Fixture, dirs: &[PathBuf], status: crate::IdentificationStatus) {
    for dir in dirs {
        fixture
            .await_identification_status(&crate::CandidateKey::folder(dir), status.clone())
            .await;
    }
}

async fn drain(fixture: &Fixture) {
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue drains");
}

/// Have musicbrainz.org turn every search away as too busy for everyone, and
/// the wait it asks for not pass.
fn turn_everyone_away(fixture: &Fixture) {
    fixture.provider.reroute_with_headers(
        SEARCH,
        503,
        "x-ratelimit-zone: global\r\nretry-after: 1\r\n",
    );
    fixture.hold_request_waits();
}

/// With more folders waiting for musicbrainz.org than the queue has places,
/// the folder behind them that the mirror has is matched, each of the others
/// says MusicBrainz is busy, and each gets its answer once it answers.
#[tokio::test(flavor = "multi_thread")]
async fn folders_waiting_for_a_busy_musicbrainz_hold_no_other_folder_up() {
    let unknown = MAX_IN_FLIGHT + 2;
    let mirror = FakeHost::start().await;
    // Ahead of the routes that lack the rest.
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    mirror.route(&barcode_of(unknown), 200, mb_search_json("mb-mirrored", "mb-mirrored-group"));
    let fixture = Fixture::mirrored(&mirror).await;
    let dirs = folders(&fixture, unknown + 1).await;
    let (waiting, mirrored) = (&dirs[..unknown], &dirs[unknown]);
    route_release(&fixture, &mirror, mirrored, "mb-mirrored");
    mirror_lacks_the_rest(&mirror);
    turn_everyone_away(&fixture);

    identify(&fixture, &dirs).await;

    fixture.await_identified_row(mirrored).await;
    assert_eq!(fixture.judgement_for(mirrored).await, (true, None));
    for dir in waiting {
        await_row(&fixture, &crate::CandidateKey::folder(dir), true).await;
    }
    assert_status(&fixture, waiting, crate::IdentificationStatus::Running).await;

    fixture.provider.reroute(SEARCH, 200, mb_search_json("mb-official", "mb-official-group"));
    route_release(&fixture, &fixture.provider, mirrored, "mb-official");
    fixture.release_request_waits();
    drain(&fixture).await;
    for dir in waiting {
        assert_eq!(fixture.judgement_for(dir).await, (true, None), "{}", dir.display());
    }
    assert!(fixture.bugs.reports().is_empty(), "{:?}", fixture.bugs.reports());
}

/// The runs in their second pass leave the places to the runs in their first,
/// which are as many as the queue has places and no more.
#[tokio::test(flavor = "multi_thread")]
async fn first_passes_fill_the_places_beside_the_second_passes() {
    let mirror = FakeHost::start().await;
    mirror_lacks_the_rest(&mirror);
    let fixture = Fixture::mirrored(&mirror).await;
    let dirs = folders(&fixture, MAX_IN_FLIGHT + 3).await;
    let (second, first) = dirs.split_at(2);
    fixture.provider.route(SEARCH, 200, NO_RELEASES);
    fixture.provider.hold(SEARCH);
    identify(&fixture, second).await;
    fixture.provider.wait_for_request(BARCODE_SEARCH, second.len()).await;

    mirror.hold(BARCODE_SEARCH);
    identify(&fixture, first).await;
    mirror.wait_for_request(BARCODE_SEARCH, second.len() + MAX_IN_FLIGHT).await;
    let (placed, over) = first.split_at(MAX_IN_FLIGHT);
    assert_status(&fixture, second, crate::IdentificationStatus::Running).await;
    assert_status(&fixture, placed, crate::IdentificationStatus::Running).await;
    assert_status(&fixture, over, crate::IdentificationStatus::Queued).await;

    // Each gives its place up as it goes on to musicbrainz.org.
    mirror.release();
    fixture.provider.wait_for_request(BARCODE_SEARCH, dirs.len()).await;
    assert_status(&fixture, &dirs, crate::IdentificationStatus::Running).await;

    fixture.provider.release();
    drain(&fixture).await;
    for dir in &dirs {
        assert!(fixture.identified_for(dir).await.is_some(), "{}", dir.display());
    }
}

/// Cancel and *Cancel all* end a run in its second pass, and Identify again on
/// it runs it again from its first pass, which waits for a place.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_in_its_second_pass_is_cancelled_and_identified_again() {
    let mirror = FakeHost::start().await;
    mirror_lacks_the_rest(&mirror);
    let fixture = Fixture::mirrored(&mirror).await;
    let dirs = folders(&fixture, MAX_IN_FLIGHT + 2).await;
    let (second, first) = dirs.split_at(2);
    fixture.provider.route(SEARCH, 200, NO_RELEASES);
    fixture.provider.hold(SEARCH);
    identify(&fixture, second).await;
    fixture.provider.wait_for_request(BARCODE_SEARCH, second.len()).await;
    mirror.hold(BARCODE_SEARCH);
    identify(&fixture, first).await;
    mirror.wait_for_request(BARCODE_SEARCH, dirs.len()).await;

    let cancelled = crate::CandidateKey::folder(&second[0]);
    fixture.identification().cancel(vec![cancelled.clone()]).await.unwrap();
    assert_not_identifying(&fixture, &cancelled).await;

    // Both wait for a place: the one cancelled, and the one still waiting for
    // musicbrainz.org in its second pass.
    identify(&fixture, second).await;
    assert_status(&fixture, second, crate::IdentificationStatus::Queued).await;

    mirror.release();
    for index in 0..second.len() {
        fixture.provider.wait_for_request(&barcode_of(index), 2).await;
    }
    fixture.provider.wait_for_request(BARCODE_SEARCH, dirs.len() + second.len()).await;
    assert_status(&fixture, &dirs, crate::IdentificationStatus::Running).await;

    fixture.identification().cancel_all().await.unwrap();
    for dir in &dirs {
        assert_not_identifying(&fixture, &crate::CandidateKey::folder(dir)).await;
    }
    fixture.provider.release();
    drain(&fixture).await;
    for dir in &dirs {
        assert!(fixture.identified_for(dir).await.is_none(), "{}", dir.display());
    }
}

/// With no mirrors, each folder's first pass needs musicbrainz.org, and keeps
/// its place while it waits for it.
#[tokio::test(flavor = "multi_thread")]
async fn a_first_pass_waiting_for_a_busy_musicbrainz_keeps_its_place() {
    let fixture = Fixture::new("first-pass-keeps-its-place").await;
    let dirs = folders(&fixture, MAX_IN_FLIGHT + 1).await;
    turn_everyone_away(&fixture);

    identify(&fixture, &dirs).await;

    let (placed, over) = dirs.split_at(MAX_IN_FLIGHT);
    for dir in placed {
        await_row(&fixture, &crate::CandidateKey::folder(dir), true).await;
    }
    assert_status(&fixture, over, crate::IdentificationStatus::Queued).await;
    fixture.identification().cancel_all().await.unwrap();
}

/// A check whose lookup waits for musicbrainz.org in its second pass holds no
/// other check up.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_in_its_second_pass_holds_no_other_check_up() {
    let mirror = FakeHost::start().await;
    mirror_lacks_the_rest(&mirror);
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.import.register_artwork_analyzer(Arc::new(PerFolderBarcodeAnalyzer));
    let dirs: Vec<PathBuf> = (0..2)
        .map(|index| {
            let dir = fixture.pictured_candidate(&format!("Album {index}"));
            fixture.temp.write(dir.join(format!("notes-{index}.txt")), format!("{index}"));
            dir
        })
        .collect();
    fixture.provider.route(SEARCH, 200, NO_RELEASES);
    // The first answers read no picture, so only the checks search a barcode.
    fixture.provider.hold(BARCODE_SEARCH);
    fixture.scan(dirs.len()).await;
    fixture.identification();

    fixture.provider.wait_for_request(BARCODE_SEARCH, dirs.len()).await;

    fixture.provider.release();
    drain(&fixture).await;
}
