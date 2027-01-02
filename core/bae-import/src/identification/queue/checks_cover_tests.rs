//! The checks beside a pick's cover and link, an Import that was asked for,
//! and bae's own failures.

use super::*;
use crate::identification::tests::cover_png;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;

/// The address of the cover that the first answer's album offers.
const COVER: &str = "/release-group/rg-title/front";

/// Identify a folder with a held picture, importing on its own, and hold the
/// download of its first answer's cover. Returns once bae asks for the cover.
async fn cover_held(name: &str, lines: &[&str]) -> (Fixture, PathBuf, gate::Gate) {
    let fixture = Fixture::importing(name).await;
    fixture.set_import_when_identified(true).await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[], lines);
    let dir = fixture.pictured_candidate("Held Album");
    readable_cover(&fixture, &dir);
    route_catalogs(&fixture, &dir, &[]);
    fixture.provider.route(COVER, 200, cover_png());
    fixture.provider.hold(COVER);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    fixture.provider.wait_for_request(COVER, 1).await;
    (fixture, dir, gate)
}

/// A decision made while the first answer's cover downloads leaves no
/// automatic import, also once the library was closed and opened.
async fn a_decision_during_the_download_imports_nothing(name: &str, decision: Decision) {
    let (fixture, dir, gate) = cover_held(name, &[]).await;
    let mut events = fixture.import.every_event();
    let key = crate::CandidateKey::folder(&dir);

    decide(&fixture, &dir, &dir, decision).await;
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
    fixture.identification().stop();
    gate.open();
    fixture.import.stop_and_join();

    let reopened = fixture.parts.start().await.unwrap();
    let mut reopened_events = reopened.every_event();
    let identification = reopened.start_identification_queue();
    fixture.provider.release();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the queue drains");
    identification.stop();
    reopened.stop_and_join();

    for event in drain_events(&mut events).into_iter().chain(drain_events(&mut reopened_events)) {
        assert!(
            !matches!(
                &event,
                ImportEvent::ImportProgress { candidate_key, .. } if *candidate_key == key
            ),
            "{decision:?}: {event:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_field_edit_while_the_cover_downloads_imports_nothing() {
    a_decision_during_the_download_imports_nothing("check-cover-field", Decision::Field).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cover_pick_while_the_cover_downloads_imports_nothing() {
    a_decision_during_the_download_imports_nothing("check-cover-pick", Decision::Cover).await;
}

/// An Import asked while the cover downloads is the person's decision: the
/// check ends, and the import goes ahead once the fetch does.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_asked_while_the_cover_downloads_ends_the_check() {
    let (fixture, dir, gate) = cover_held("check-cover-asked", &[]).await;
    let key = crate::CandidateKey::folder(&dir);
    let mut events = fixture.import.every_event();

    fixture.import.start_import(&key).await.unwrap();
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
    fixture.provider.release();

    assert_eq!(await_import_ending(&mut events, &key).await.1, None);
    assert_eq!(imported_records(&fixture).await, ["musicbrainz mb-title"]);
    gate.open();
    finish(&fixture).await;
}

/// A check that confirms the match before its cover arrives leaves the fetch
/// to import the folder.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_done_before_the_cover_arrives_imports_when_the_fetch_ends() {
    let (fixture, dir, gate) = cover_held("check-before-cover", &["printed on the sleeve"]).await;
    let key = crate::CandidateKey::folder(&dir);
    let mut events = fixture.import.every_event();

    gate.open();
    fixture
        .await_state(&dir, |row| format!("{:?}", row.signals).contains("printed on the sleeve"))
        .await;
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
    assert!(
        !drain_events(&mut events)
            .iter()
            .any(|event| matches!(event, ImportEvent::ImportProgress { .. })),
        "the import waits for the cover"
    );
    fixture.provider.release();

    assert_eq!(await_import_ending(&mut events, &key).await.1, None);
    finish(&fixture).await;
}

/// A release that the person picked comes back, with its link, records and
/// cover, when a later run's first match is wrong and its check finds several.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_picked_by_hand_comes_back_after_a_wrong_match() {
    let fixture = Fixture::new("check-hand-pick").await;
    fixture.set_identify_automatically(false).await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE"), ("mb-other", "GB")]);
    let probed = fixture.probed_total_ms(&dir);
    let release = mb_release_json("mb-hand", "rg-hand", &[probed, 0]);
    fixture.provider.route("/release/mb-hand?", 200, release);
    fixture.provider.route("/release-group/rg-hand/front", 200, cover_png());
    fixture.scan(1).await;
    let key = crate::CandidateKey::folder(&dir);
    let record = LookupRef::new(LookupCatalog::MusicBrainz, "mb-hand");
    let link = bae_identify::PressingLink { record: record.clone(), partners: Vec::new() };
    fixture
        .import
        .select_candidate_release(key.clone(), link, crate::CatalogApplySteps::unread())
        .await
        .unwrap();
    let hand_picked = stored_draft(&fixture, &dir).await.0;
    let hand_linked = fixture.stored_for(&dir).await.unwrap().release_link;

    fixture.identification().rerun_identify(key).await.unwrap();
    fixture
        .await_state(&dir, |row| row.metadata_author == crate::MetadataAuthor::Identification)
        .await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));
    gate.open();
    finish(&fixture).await;

    assert_eq!(stored_draft(&fixture, &dir).await.0, hand_picked);
    assert_eq!(fixture.stored_for(&dir).await.unwrap().release_link, hand_linked);
    assert!(fixture.context.tables.source_release(&record).await.unwrap().is_some());
}

/// What a check that bae fails leaves: the first answer, its draft and the
/// mark, an error on the row with a Retry, and no import.
async fn assert_check_failed(
    fixture: &Fixture,
    dir: &Path,
    first: &(crate::CandidateMetadataDraft, u64),
    events: &mut crate::ImportEvents,
) {
    let key = crate::CandidateKey::folder(dir);
    finish(fixture).await;
    assert!(owed(fixture, &fixture.content_hash(dir)).await);
    assert!(!pictures_read(fixture, dir).await);
    assert_eq!(picked(fixture, dir).await.as_deref(), Some("mb-title"));
    assert_eq!(&stored_draft(fixture, dir).await, first);
    let (_, live) = queue_item(fixture, &key).await;
    assert!(
        matches!(live.row.standing, Some(crate::PendingStanding::Error { .. })),
        "{:?}",
        live.row.standing
    );
    assert!(
        live.row.actions.contains(&crate::CandidateAction::RetryIdentification),
        "{:?}",
        live.row.actions
    );
    assert_no_import(fixture, events, &key, "bae failed the check").await;
}

/// A folder whose first answer is stored while bae imports on its own, with
/// its check held.
async fn held_check(name: &str) -> (Fixture, PathBuf, gate::Gate) {
    let fixture = Fixture::importing(name).await;
    fixture.set_import_when_identified(true).await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    readable_cover(&fixture, &dir);
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    (fixture, dir, gate)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_ends_in_bae_s_own_error_keeps_the_first_answer() {
    let (fixture, dir, gate) = held_check("check-broke").await;
    let mut events = fixture.import.every_event();
    first_answer(&fixture, &dir).await;
    let first = stored_draft(&fixture, &dir).await;
    // The check's run fails to keep what it read of its match's album.
    let album = serde_json::json!({
        "id": "rg-code",
        "title": "Album",
        "relations": [{
            "target-type": "url",
            "type": "discogs",
            "url": { "resource": "https://www.discogs.com/master/4242" }
        }]
    });
    fixture.provider.route("/release-group/rg-code?", 200, album.to_string());
    crate::tables::ImportTables::fail_album_link_writes_for_test(fixture.temp.path()).await;
    gate.open();

    assert_check_failed(&fixture, &dir, &first, &mut events).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_whose_write_fails_keeps_the_first_answer() {
    let (fixture, dir, gate) = held_check("check-unwritten").await;
    let mut events = fixture.import.every_event();
    first_answer(&fixture, &dir).await;
    let first = stored_draft(&fixture, &dir).await;
    crate::tables::ImportTables::fail_check_writes_for_test(fixture.temp.path()).await;
    gate.open();

    assert_check_failed(&fixture, &dir, &first, &mut events).await;
}

/// A check that bae failed, while the store refused to say so, shows its
/// failure once the store works.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_check_shows_its_failure_once_the_store_works() {
    let (fixture, dir, gate) = held_check("check-failure-refused").await;
    let mut events = fixture.import.every_event();
    first_answer(&fixture, &dir).await;
    let first = stored_draft(&fixture, &dir).await;
    crate::tables::ImportTables::fail_check_writes_for_test(fixture.temp.path()).await;
    crate::tables::ImportTables::refuse_check_stops_for_test(fixture.temp.path()).await;
    gate.open();
    fixture.bugs.reported_about("planted: no stop is stored").await;
    crate::tables::ImportTables::take_check_stops_for_test(fixture.temp.path()).await;

    assert_check_failed(&fixture, &dir, &first, &mut events).await;
}
