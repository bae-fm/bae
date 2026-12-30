//! The cover of an identification's pick: fetched once the match is stored,
//! kept as a failure the pane retries when it does not arrive, ended by a
//! decision about the candidate, and waited for by its import.

use super::*;
use crate::identification::tests::*;
use crate::tables::{PickCover, PickCoverState};
use bae_catalogs::test_releases::mb_release_json;
use bae_identify::{CoverFailure, IdentifyStateView};
use bae_util::test_channels::HANG_GUARD;
use std::path::{Path, PathBuf};

#[path = "pick_cover_order_tests.rs"]
mod orders;

/// The address of the cover that the matched release's group offers.
const COVER: &str = "/release-group/rg-cover/front";

/// The folder's own picture, which its draft has before any match.
const FOLDERS_OWN: &str = "cover.png";

/// A disc-ID candidate with a picture of its own, scanned, whose one release a
/// run picks unattended. The release offers a cover at [`COVER`], which
/// answers with `status` and `body`.
async fn matchable(
    fixture: &Fixture,
    status: u16,
    body: Vec<u8>,
) -> (PathBuf, crate::CandidateKey) {
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.temp.write(dir.join(FOLDERS_OWN), cover_png());
    fixture.route_disc_id_match(&dir, "mb-cover", "rg-cover", 2);
    fixture.provider.route(COVER, status, body);
    fixture.scan(1).await;
    let key = crate::CandidateKey::folder(&dir);
    (dir, key)
}

/// Identify `dir` and return once its match is stored and the download of the
/// match's cover is held.
async fn identify_with_cover_held(fixture: &Fixture, dir: &Path) {
    fixture.provider.hold(COVER);
    fixture.start_explicit_lookup(dir);
    fixture.provider.wait_for_request(COVER, 1).await;
}

/// Identify `dir` and return once the run and the fetch of its pick's cover
/// are over.
async fn identify(fixture: &Fixture, dir: &Path) {
    fixture.start_explicit_lookup(dir);
    drained(fixture).await;
}

async fn drained(fixture: &Fixture) {
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue has nothing left to do");
}

async fn pick_cover(fixture: &Fixture, dir: &Path) -> Option<PickCover> {
    fixture.tables().load_pick_cover(&fixture.content_hash(dir)).await.unwrap()
}

/// The failed cover the pane states under the match.
async fn cover_failure(fixture: &Fixture, dir: &Path) -> Option<CoverFailure> {
    let pane = fixture.pane(dir).await.expect("the candidate reads back");
    match pane.resumed_identify_state {
        IdentifyStateView::Found { cover_failure, .. } => cover_failure,
        other => panic!("the pane shows the match, got {other:?}"),
    }
}

async fn draft_cover(fixture: &Fixture, dir: &Path) -> crate::CoverSelection {
    let pane = fixture.pane(dir).await.expect("the candidate reads back");
    pane.draft().expect("a draft").cover.clone().expect("the draft has a cover").selection()
}

fn is_the_catalogs(cover: &crate::CoverSelection) -> bool {
    matches!(cover, crate::CoverSelection::Remote(image, _) if image.url.ends_with(COVER))
}

fn is_the_folders_own(cover: &crate::CoverSelection) -> bool {
    *cover == crate::CoverSelection::Local(FOLDERS_OWN.to_string())
}

/// The match stands as stored: the candidate is identified, and its draft is
/// the pick's.
async fn assert_matched(fixture: &Fixture, dir: &Path, key: &crate::CandidateKey) {
    let row = fixture.stored_for(dir).await.expect("the candidate's row");
    assert_eq!(row.metadata_author, crate::MetadataAuthor::Identification);
    assert!(row.release_link.is_some(), "the candidate is linked to the pick");
    let (_, live) = queue_item(fixture, key).await;
    assert_eq!(live.row.standing, Some(crate::PendingStanding::Identified));
}

/// The release of `key` that the import `events` reports ends with.
async fn imported_release(events: &mut crate::ImportEvents, key: &crate::CandidateKey) -> String {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = events.recv().await.expect("the import event bus stays open");
            let ImportEvent::ImportProgress { candidate_key, progress } = event else {
                continue;
            };
            if candidate_key != *key {
                continue;
            }
            match progress {
                crate::ImportProgress::Complete { id, .. } => return id,
                crate::ImportProgress::Failed { error, .. } => panic!("the import failed: {error}"),
                _ => {}
            }
        }
    })
    .await
    .expect("the import completes")
}

/// What the imported release's cover is made from, once the import `events`
/// reports ends.
async fn imported_cover(
    fixture: &Fixture,
    events: &mut crate::ImportEvents,
    key: &crate::CandidateKey,
) -> Option<bae_records::CoverSource> {
    let release_id = imported_release(events, key).await;
    bae_records::test_fixtures::test_records(&fixture.db)
        .cover_source_for_test(&release_id)
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_match_shows_while_its_cover_downloads() {
    let fixture = Fixture::new("match-before-cover").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;

    identify_with_cover_held(&fixture, &dir).await;

    assert_matched(&fixture, &dir, &key).await;
    let (_, live) = queue_item(&fixture, &key).await;
    assert_eq!(live.identifying(), None, "identification has ended");
    assert!(
        live.row.actions.contains(&crate::CandidateAction::Import)
            && !live.row.actions.contains(&crate::CandidateAction::CancelIdentification),
        "{:?}",
        live.row.actions
    );
    let list = list_subscription(&fixture, page_window(50)).await;
    let page = next_page(&fixture, &list).await;
    assert_eq!(counted(&page, crate::PendingFilter::Identified), 1);
    assert_eq!(counted(&page, crate::PendingFilter::InProgress), 0);
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await), "the draft keeps its cover");
    assert_eq!(cover_failure(&fixture, &dir).await, None);

    fixture.finish_reading().await;

    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await), "the fetched cover arrives");
    assert_eq!(pick_cover(&fixture, &dir).await, None, "nothing is left to fetch");
    let stored = crate::tables::preparations::stored_preparation(
        &fixture.tables(),
        &fixture.content_hash(&dir),
    )
    .await
    .unwrap()
    .expect("the identified candidate is prepared");
    let Some(crate::cover_art::PreparedCover::Remote { fetched, .. }) = stored.metadata.cover
    else {
        panic!("the draft's cover is the catalog's, got {:?}", stored.metadata.cover);
    };
    assert_eq!(fetched.bytes, cover_png(), "the cover's bytes are stored with the draft");
}

/// A failed cover keeps the match and the draft's cover, and its Retry
/// fetches the cover alone.
async fn a_failed_cover_keeps_the_match(
    name: &str,
    status: u16,
    body: Vec<u8>,
    states: impl Fn(&CoverFailure) -> bool,
) {
    let fixture = Fixture::new(name).await;
    let (dir, key) = matchable(&fixture, status, body).await;

    identify(&fixture, &dir).await;

    assert_matched(&fixture, &dir, &key).await;
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await), "the draft keeps its cover");
    let failure = cover_failure(&fixture, &dir).await.expect("the pane states the failure");
    assert!(states(&failure), "{failure:?}");
    assert_eq!(fixture.bugs.reports(), Vec::new(), "the catalog's failure is no bug");
    let asked = fixture.provider.requests().len();

    fixture.provider.reroute(COVER, 200, cover_png());
    assert_eq!(
        fixture.identification().pane_retry_cover(key.clone()).await.unwrap(),
        crate::PaneOutcome::Done
    );
    drained(&fixture).await;

    let retried = fixture.provider.requests().split_off(asked);
    assert!(
        retried.len() == 1 && retried[0].contains(COVER),
        "Retry asks for the cover alone: {retried:?}"
    );
    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await));
    assert_eq!(cover_failure(&fixture, &dir).await, None);
    assert_matched(&fixture, &dir, &key).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cover_the_host_refuses_keeps_the_match_and_retries_alone() {
    a_failed_cover_keeps_the_match("cover-refused", 500, b"server error".to_vec(), |failure| {
        matches!(
            failure,
            CoverFailure::Lookup(bae_catalogs::search::SourceFailure {
                source: bae_catalogs::catalog::Catalog::MusicBrainz,
                failure: bae_catalogs::LookupFailure::Provider { status: Some(500) },
            })
        )
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_that_is_no_image_keeps_the_match_and_retries_alone() {
    a_failed_cover_keeps_the_match("cover-no-image", 200, b"no picture here".to_vec(), |failure| {
        matches!(failure, CoverFailure::Other(_))
    })
    .await;
}

/// A catalog with no picture at the address ends the fetch with nothing
/// stored.
#[tokio::test(flavor = "multi_thread")]
async fn a_catalog_with_no_picture_leaves_no_failure() {
    let fixture = Fixture::new("cover-absent").await;
    let (dir, key) = matchable(&fixture, 404, Vec::new()).await;

    identify(&fixture, &dir).await;

    assert_matched(&fixture, &dir, &key).await;
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
    assert_eq!(pick_cover(&fixture, &dir).await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cover_bae_cannot_keep_keeps_the_match_and_is_reported() {
    let fixture = Fixture::new("cover-unkept").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    crate::tables::ImportTables::refuse_remote_covers_for_test(fixture.temp.path()).await;

    identify(&fixture, &dir).await;

    assert_matched(&fixture, &dir, &key).await;
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
    assert!(matches!(cover_failure(&fixture, &dir).await, Some(CoverFailure::Other(_))));
    let reports = fixture.bugs.reports();
    assert!(
        matches!(&reports[..], [(operation, _)] if operation == "Keep the cover of an identification's pick"),
        "{reports:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_asked_during_the_download_takes_the_new_cover() {
    let fixture = Fixture::importing("cover-import-waits").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let mut events = fixture.import.every_event();

    assert_eq!(fixture.import.start_import(&key).await.unwrap(), crate::ImportStart::WhenPickReady);
    let (_, live) = queue_item(&fixture, &key).await;
    assert!(
        !live.row.actions.contains(&crate::CandidateAction::Import),
        "the row stops offering Import once it was asked: {:?}",
        live.row.actions
    );
    fixture.provider.release();

    assert_eq!(
        imported_cover(&fixture, &mut events, &key).await,
        Some(bae_records::CoverSource::Original),
        "the import is of the catalog's cover"
    );
}

/// A reader that finds nothing on a picture.
struct BlankPictures;

impl crate::extraction::ArtworkAnalyzer for BlankPictures {
    fn analyze(
        &self,
        _image: &[u8],
    ) -> Result<crate::extraction::ArtworkAnalysis, crate::extraction::ArtworkUnreadable> {
        Ok(crate::extraction::ArtworkAnalysis { barcodes: Vec::new(), text_lines: Vec::new() })
    }
}

/// The download fails while the answer still owes its check, and the check
/// then imports with the cover the draft has.
#[tokio::test(flavor = "multi_thread")]
async fn an_automatic_import_goes_ahead_after_a_failed_download() {
    let fixture = Fixture::importing("cover-failed-import").await;
    fixture.set_import_when_identified(true).await;
    fixture.import.register_artwork_analyzer(std::sync::Arc::new(BlankPictures));
    let (dir, key) = matchable(&fixture, 500, b"server error".to_vec()).await;
    let mut events = fixture.import.every_event();

    fixture.start_explicit_lookup(&dir);

    assert!(
        matches!(
            imported_cover(&fixture, &mut events, &key).await,
            Some(bae_records::CoverSource::ReleaseFile { .. })
        ),
        "the import is of the cover the draft had"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_title_edited_during_the_download_stays_and_the_cover_arrives() {
    let fixture = Fixture::new("cover-after-edit").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;

    fixture
        .import
        .set_candidate_edit_field(
            &key,
            crate::DraftFieldEdit::Text {
                field: crate::CandidateEditField::AlbumTitle,
                value: "Retitled".to_string(),
            },
        )
        .await
        .unwrap();
    fixture.finish_reading().await;

    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await));
    let rows = fixture
        .tables()
        .load_import_candidate_pane_rows(&fixture.content_hash(&dir))
        .await
        .unwrap();
    assert_eq!(rows.draft.album_title, "Retitled");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cover_chosen_during_the_download_stays_and_the_waiting_import_takes_it() {
    let fixture = Fixture::importing("cover-chosen-meanwhile").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let mut events = fixture.import.every_event();
    fixture.import.start_import(&key).await.unwrap();

    fixture
        .import
        .set_candidate_cover(&key, crate::CoverSelection::Local(FOLDERS_OWN.to_string()))
        .await
        .unwrap();

    // The download is still held: the import does not wait for it any more.
    assert!(matches!(
        imported_cover(&fixture, &mut events, &key).await,
        Some(bae_records::CoverSource::ReleaseFile { .. })
    ));
    fixture.finish_reading().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn choosing_a_cover_after_a_failed_download_removes_the_failure() {
    let fixture = Fixture::new("cover-failed-then-chosen").await;
    let (dir, key) = matchable(&fixture, 500, b"server error".to_vec()).await;
    identify(&fixture, &dir).await;

    fixture
        .import
        .set_candidate_cover(&key, crate::CoverSelection::Local(FOLDERS_OWN.to_string()))
        .await
        .unwrap();

    assert_eq!(cover_failure(&fixture, &dir).await, None);
    assert_eq!(pick_cover(&fixture, &dir).await, None);
}

/// A decision about the candidate made during the download ends the fetch and
/// drops the import that waited for it.
enum Decision {
    ClearTheDraft,
    Unlink,
    Skip,
}

async fn a_decision_ends_the_fetch(name: &str, decision: Decision) {
    let fixture = Fixture::importing(name).await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let mut events = fixture.import.every_event();
    fixture.import.start_import(&key).await.unwrap();

    match decision {
        Decision::ClearTheDraft => {
            fixture.import.clear_candidate_metadata(key.clone()).await.map(drop)
        }
        Decision::Unlink => fixture.import.unlink_candidate_release(key.clone()).await.map(drop),
        Decision::Skip => fixture.import.set_candidate_skipped(key.clone(), true).await,
    }
    .expect("the decision is stored");
    assert_eq!(pick_cover(&fixture, &dir).await, None, "the decision ends the fetch");
    fixture.finish_reading().await;

    if let Some(cover) = fixture.pane(&dir).await.and_then(|pane| pane.draft().cloned()) {
        assert!(
            !cover.cover.as_ref().is_some_and(|cover| is_the_catalogs(&cover.selection())),
            "the ended fetch writes no cover"
        );
    }
    assert_no_import(&fixture, &mut events, &key, "a decision ended the fetch").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cleared_draft_gets_no_cover_and_no_import() {
    a_decision_ends_the_fetch("cover-cleared", Decision::ClearTheDraft).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unlinked_release_gets_no_cover_and_no_import() {
    a_decision_ends_the_fetch("cover-unlinked", Decision::Unlink).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_skipped_candidate_gets_no_cover_and_no_import() {
    a_decision_ends_the_fetch("cover-skipped", Decision::Skip).await;
}

/// The setting counts when a pick's first fetch ends: turning it on imports
/// nothing already identified, retried cover or not.
#[tokio::test(flavor = "multi_thread")]
async fn a_retried_cover_with_the_setting_turned_on_since_imports_nothing() {
    let fixture = Fixture::importing("cover-retry-setting").await;
    let (dir, key) = matchable(&fixture, 500, b"server error".to_vec()).await;
    identify(&fixture, &dir).await;
    fixture.set_import_when_identified(true).await;
    fixture.provider.reroute(COVER, 200, cover_png());
    let mut events = fixture.import.every_event();

    fixture.identification().pane_retry_cover(key.clone()).await.unwrap();
    drained(&fixture).await;

    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await));
    assert_no_import(&fixture, &mut events, &key, "the cover was retried").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_asked_during_a_retry_waits_for_it() {
    let fixture = Fixture::importing("cover-retry-import").await;
    let (dir, key) = matchable(&fixture, 500, b"server error".to_vec()).await;
    identify(&fixture, &dir).await;
    fixture.provider.reroute(COVER, 200, cover_png());
    fixture.provider.hold(COVER);
    fixture.identification().pane_retry_cover(key.clone()).await.unwrap();
    fixture.provider.wait_for_request(COVER, 2).await;
    let mut events = fixture.import.every_event();

    assert_eq!(fixture.import.start_import(&key).await.unwrap(), crate::ImportStart::WhenPickReady);
    fixture.provider.release();

    assert_eq!(
        imported_cover(&fixture, &mut events, &key).await,
        Some(bae_records::CoverSource::Original)
    );
}

/// Close the fixture's library: its identification queue, then its import.
async fn close_library(fixture: &Fixture) {
    let identification = fixture.identification().clone();
    let import = fixture.import.clone();
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        import.stop_and_join();
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_library_closed_during_the_download_fetches_and_imports_when_opened() {
    let fixture = Fixture::importing("cover-closed-mid-fetch").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    fixture.import.start_import(&key).await.unwrap();
    close_library(&fixture).await;
    fixture.provider.release();
    assert!(
        matches!(
            pick_cover(&fixture, &dir).await.map(|pick| pick.state),
            Some(PickCoverState::ToFetch { import_asked: true })
        ),
        "the closed library keeps the cover to fetch and the asked import"
    );

    let reopened = fixture.parts.start().await.unwrap();
    let mut events = reopened.every_event();
    let identification = reopened.start_identification_queue();

    assert_eq!(
        imported_cover(&fixture, &mut events, &key).await,
        Some(bae_records::CoverSource::Original)
    );
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        reopened.stop_and_join();
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_library_closed_after_a_failed_download_fetches_nothing_when_opened() {
    let fixture = Fixture::new("cover-closed-failed").await;
    let (dir, _key) = matchable(&fixture, 500, b"server error".to_vec()).await;
    identify(&fixture, &dir).await;
    close_library(&fixture).await;
    let asked = fixture.provider.requests().len();

    let reopened = fixture.parts.start().await.unwrap();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the reopened queue has nothing to do");

    assert_eq!(fixture.provider.requests().len(), asked, "nothing is fetched again");
    assert!(cover_failure(&fixture, &dir).await.is_some(), "the line stays");
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        reopened.stop_and_join();
    })
    .await;
}

/// Removing the folder that a cover is to fetch for ends the fetch, while
/// another folder of the same files stays.
#[tokio::test(flavor = "multi_thread")]
async fn removing_the_identified_copy_during_the_download_ends_the_fetch() {
    let fixture = Fixture::new("cover-copy-removed").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let copy = fixture.disc_id_candidate("Copy");
    for folder in [&dir, &copy] {
        let cover = fixture.temp.write(folder.join(FOLDERS_OWN), cover_png());
        stamp_fixture_modified_at(&fixture.temp, &cover);
    }
    fixture.route_disc_id_match(&dir, "mb-cover", "rg-cover", 2);
    fixture.provider.route(COVER, 200, cover_png());
    fixture.scan(2).await;
    let content_hash = fixture.content_hash(&dir);
    assert_eq!(fixture.content_hash(&copy), content_hash, "the folders hold the same files");
    identify_with_cover_held(&fixture, &dir).await;

    fixture.temp.remove(&dir);
    fixture.rescan(&fixture.import, 1).await;

    assert_eq!(fixture.tables().load_pick_cover(&content_hash).await.unwrap(), None);
    fixture.finish_reading().await;
    assert!(is_the_folders_own(&draft_cover(&fixture, &copy).await));
}

#[tokio::test(flavor = "multi_thread")]
async fn combining_the_release_during_the_download_ends_the_fetch() {
    let fixture = Fixture::importing("cover-combined").await;
    let other = fixture.pictured_candidate("Other");
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.temp.write(dir.join(FOLDERS_OWN), cover_png());
    fixture.route_disc_id_match(&dir, "mb-cover", "rg-cover", 2);
    fixture.provider.route(COVER, 200, cover_png());
    fixture.scan(2).await;
    let content_hash = fixture.content_hash(&dir);
    let key = crate::CandidateKey::folder(&dir);
    identify_with_cover_held(&fixture, &dir).await;
    let mut events = fixture.import.every_event();
    fixture.import.start_import(&key).await.unwrap();

    fixture
        .import
        .combine_candidates(vec![key.clone(), crate::CandidateKey::folder(&other)])
        .await
        .unwrap();

    assert_eq!(fixture.tables().load_pick_cover(&content_hash).await.unwrap(), None);
    fixture.finish_reading().await;
    assert_no_import(&fixture, &mut events, &key, "the release was combined").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_retry_is_refused_while_the_release_imports() {
    let fixture = Fixture::new("cover-retry-importing").await;
    let (dir, key) = matchable(&fixture, 500, b"server error".to_vec()).await;
    identify(&fixture, &dir).await;
    fixture.import.claim_candidate_for_import(&key, "import-1").await;
    let asked = fixture.provider.requests().len();

    assert_eq!(
        fixture.identification().pane_retry_cover(key.clone()).await.unwrap(),
        crate::PaneOutcome::Failed
    );
    drained(&fixture).await;

    assert_eq!(fixture.provider.requests().len(), asked, "nothing is fetched");
    assert!(
        matches!(
            pick_cover(&fixture, &dir).await.map(|pick| pick.state),
            Some(PickCoverState::Failed { .. })
        ),
        "the failure stays"
    );
}

/// An import does not wait for a fetch that stopped without storing how it
/// ended.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_goes_ahead_when_the_fetch_s_end_cannot_be_stored() {
    let fixture = Fixture::importing("cover-end-unstored").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let mut events = fixture.import.every_event();
    fixture.import.start_import(&key).await.unwrap();
    crate::tables::ImportTables::refuse_remote_covers_for_test(fixture.temp.path()).await;
    crate::tables::ImportTables::refuse_pick_cover_changes_for_test(fixture.temp.path()).await;

    fixture.provider.release();

    assert!(matches!(
        imported_cover(&fixture, &mut events, &key).await,
        Some(bae_records::CoverSource::ReleaseFile { .. })
    ));
}

/// A library whose covers left to fetch can't be read offers Import again
/// where it was asked, and an import forgets the cover it will not get.
#[tokio::test(flavor = "multi_thread")]
async fn a_library_that_cannot_read_the_covers_left_to_fetch_offers_import() {
    let fixture = Fixture::importing("cover-left-unread").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    fixture.import.start_import(&key).await.unwrap();
    close_library(&fixture).await;
    fixture.provider.release();
    crate::tables::ImportTables::damage_pick_covers_for_test(fixture.temp.path()).await;

    let reopened = fixture.parts.start().await.unwrap();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the reopened queue has nothing to do");

    let (_, live) = queue_item(&fixture, &key).await;
    assert!(live.row.actions.contains(&crate::CandidateAction::Import), "{:?}", live.row.actions);
    reopened.claim_candidate_for_import(&key, "import-1").await;
    assert_eq!(pick_cover(&fixture, &dir).await, None);
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        reopened.stop_and_join();
    })
    .await;
}

/// The front of the matched release, its own cover, which the mirror says
/// nothing about.
const OWN_FRONT: &str = "/release/mb-mirrored/front";
/// The request for the Discogs release the matched release links.
const DISCOGS_RELEASE: &str = "/releases/5550001";
/// The picture discogs.com lists for that release, and the mirror doesn't.
const DISCOGS_FRONT: &str = "/discogs-front.png";

/// A disc-ID candidate with a picture of its own, scanned, in a library with
/// both mirrors picked and a Discogs key. The mirror's one release
/// links a Discogs release; the archive answers for the release's own front
/// with `own`, and discogs.com lists a picture for the Discogs release.
async fn mirrored_matchable(
    mirror: &bae_util::test_host::FakeHost,
    own: u16,
) -> (Fixture, PathBuf) {
    let linked =
        serde_json::json!([{ "url": { "resource": "https://www.discogs.com/release/5550001" } }]);
    mirrored_matchable_linking(mirror, own, linked).await
}

/// [`mirrored_matchable`] whose release has the address relations `relations`.
async fn mirrored_matchable_linking(
    mirror: &bae_util::test_host::FakeHost,
    own: u16,
    relations: serde_json::Value,
) -> (Fixture, PathBuf) {
    let fixture = Fixture::mirrored(mirror).await;
    fixture.use_discogs().await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.temp.write(dir.join(FOLDERS_OWN), cover_png());
    let probed = fixture.probed_total_ms(&dir);
    let mut release: serde_json::Value =
        serde_json::from_str(&mb_release_json("mb-mirrored", "rg-mirrored", &[probed, 0]))
            .expect("release fixture parses");
    let document = release.as_object_mut().expect("a release document");
    // A mirror says nothing of what the archive has.
    document.remove("cover-art-archive");
    document.insert("relations".to_string(), relations);
    mirror.route("/release/mb-mirrored?", 200, release.to_string());
    release["media"][0]["discs"] =
        serde_json::json!([{ "id": crate::identification::tests::FIXTURE_DISC_ID }]);
    mirror.route("/discid/", 200, serde_json::json!({ "releases": [release] }).to_string());
    mirror.route("/release-group/rg-mirrored?", 200, r#"{"id":"rg-mirrored","title":"Album"}"#);
    mirror.route(DISCOGS_RELEASE, 200, r#"{"id":5550001,"title":"Album"}"#);
    fixture.provider.route(OWN_FRONT, own, cover_png());
    let front = format!("https://images.example{DISCOGS_FRONT}");
    fixture.provider.route(
        DISCOGS_RELEASE,
        200,
        serde_json::json!({
            "id": 5550001,
            "title": "Album",
            "images": [{ "type": "primary", "uri": front }],
        })
        .to_string(),
    );
    fixture.provider.route(DISCOGS_FRONT, 200, cover_png());
    fixture.scan(1).await;
    (fixture, dir)
}

fn is_at(cover: &crate::CoverSelection, address: &str) -> bool {
    matches!(cover, crate::CoverSelection::Remote(image, _) if image.url.ends_with(address))
}

/// Picks `server` for Discogs in a build with mirrors, leaving what is under
/// way to go on.
async fn pick_discogs_server(fixture: &Fixture, server: bae_catalogs::servers::CatalogServer) {
    bae_preferences::PreferencesRow::new(fixture.db.clone())
        .set_catalog_server(
            bae_catalogs::servers::BuildServers::MirrorsAndOfficial,
            bae_catalogs::catalog::LookupCatalog::Discogs,
            server,
        )
        .await
        .unwrap();
}

/// [`identify`], with discogs.com picked while the pick waits for the
/// release's own cover: the releases are read from the mirror, and what comes
/// after that cover is asked with discogs.com picked.
async fn identify_and_pick_discogs_com(fixture: &Fixture, dir: &Path) {
    use bae_catalogs::servers::CatalogServer;
    fixture.provider.hold(OWN_FRONT);
    tokio::join!(identify(fixture, dir), async {
        fixture.provider.wait_for_request(OWN_FRONT, 1).await;
        pick_discogs_server(fixture, CatalogServer::Official).await;
        fixture.provider.release();
    });
}

/// Neither a run's reads nor its pick ask discogs.com for a picture while a
/// cover before the Discogs release's gives one.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_whose_own_cover_is_there_asks_discogs_com_for_no_picture() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 200).await;

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, OWN_FRONT));
    assert_eq!(mirror.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 0);
}

/// Where the release's own cover is not there, the pick asks discogs.com what
/// the Discogs release read from the mirror lists, and takes that picture.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_asks_discogs_com_when_its_covers_come_to_a_discogs_release() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(fixture.provider.count_containing("/release-group/rg-mirrored/front"), 0);
}

/// A release the mirror answers for says nothing of its own cover: the pick
/// asks the archive for it, and takes the release group's where it has none.
#[tokio::test(flavor = "multi_thread")]
async fn a_mirrored_release_with_no_front_of_its_own_takes_the_albums() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable_linking(&mirror, 404, serde_json::json!([])).await;
    let album = "/release-group/rg-mirrored/front";
    fixture.provider.route(album, 200, cover_png());

    identify(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, album));
    assert_eq!(fixture.provider.count_containing(OWN_FRONT), 1);
    assert_eq!(cover_failure(&fixture, &dir).await, None);
}

/// discogs.com can have deleted a page that the mirror still has: its 404 says
/// it lists no picture, which is no failure to retry.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_discogs_com_no_longer_has_fails_no_fetch() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.reroute(DISCOGS_RELEASE, 404, "not found");

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(cover_failure(&fixture, &dir).await, None);
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
}

/// A release discogs.com no longer has lists no picture, so a pick goes on to
/// its master's.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_of_a_release_discogs_com_no_longer_has_takes_the_masters_picture() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.use_discogs().await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let track = |position: &str| {
        serde_json::json!({ "position": position, "title": "Track Title", "duration": "0:01",
            "type_": "track" })
    };
    let release = serde_json::json!({ "id": 5550001, "title": "Album", "master_id": 777,
        "artists": [{ "id": 1, "name": "Artist Name" }],
        "tracklist": [track("1"), track("2")] });
    mirror.route(DISCOGS_RELEASE, 200, release.to_string());
    mirror.route("/masters/777", 200, r#"{"id":777,"title":"Album"}"#);
    fixture.provider.route(DISCOGS_RELEASE, 404, "not found");
    let front = format!("https://images.example{DISCOGS_FRONT}");
    let master = serde_json::json!({ "id": 777, "title": "Album",
        "images": [{ "type": "primary", "uri": front }] });
    fixture.provider.route("/masters/777", 200, master.to_string());
    fixture.provider.route(DISCOGS_FRONT, 200, cover_png());
    fixture.scan(1).await;

    let pressing = bae_identify::PressingLink {
        record: bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::Discogs,
            "5550001".to_string(),
        ),
        partners: vec![],
    };
    // The release is read from the mirror, and discogs.com is picked before
    // its pictures are asked for.
    mirror.hold("/masters/777");
    let picking = fixture.import.select_candidate_release(
        crate::CandidateKey::folder(&dir),
        pressing,
        crate::CatalogApplySteps::unread(),
    );
    let (picked, ()) = tokio::join!(picking, async {
        mirror.wait_for_request("/masters/777", 1).await;
        pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
        mirror.release();
    });
    picked.unwrap();

    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
}

/// A failed request for a list of pictures, where no later cover gives one,
/// fails the fetch and names Discogs; Retry goes through the covers again and
/// asks for the list once more.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_list_of_pictures_names_discogs_and_retry_asks_for_it_again() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.reroute(DISCOGS_RELEASE, 500, "server error");

    identify_and_pick_discogs_com(&fixture, &dir).await;

    let failure = cover_failure(&fixture, &dir).await.expect("the pane states the failure");
    assert!(
        matches!(
            failure,
            CoverFailure::Lookup(bae_catalogs::search::SourceFailure {
                source: bae_catalogs::catalog::Catalog::Discogs,
                ..
            })
        ),
        "{failure:?}"
    );

    let front = format!("https://images.example{DISCOGS_FRONT}");
    fixture.provider.reroute(
        DISCOGS_RELEASE,
        200,
        serde_json::json!({ "id": 5550001, "images": [{ "type": "primary", "uri": front }],
            "title": "Album" })
        .to_string(),
    );
    fixture.identification().pane_retry_cover(crate::CandidateKey::folder(&dir)).await.unwrap();
    drained(&fixture).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
    assert_eq!(cover_failure(&fixture, &dir).await, None);
}

/// A fetch that resumes when the library opens goes through the stored covers
/// too.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_resumed_on_opening_goes_on_to_the_next_cover() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.hold(OWN_FRONT);
    fixture.start_explicit_lookup(&dir);
    fixture.provider.wait_for_request(OWN_FRONT, 1).await;
    pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
    close_library(&fixture).await;
    fixture.provider.release();

    let reopened = fixture.parts.start().await.unwrap();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the queue has nothing left to do");

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        reopened.stop_and_join();
    })
    .await;
}

/// The picker of a candidate linked to a pressing read from the mirror asks
/// discogs.com for the pictures of its Discogs release while discogs.com is
/// picked; with the mirror picked it offers the other pictures, and no error.
#[tokio::test(flavor = "multi_thread")]
async fn a_picker_asks_discogs_com_for_a_mirrored_releases_pictures_while_it_is_picked() {
    use bae_catalogs::servers::CatalogServer;
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 200).await;
    identify(&fixture, &dir).await;
    let key = crate::CandidateKey::folder(&dir);
    // The archive lists no index of the release's or the group's pictures.
    fixture.provider.route("/release/mb-mirrored", 404, "");
    fixture.provider.route("/release-group/rg-mirrored", 404, "");
    let offered = || async {
        let covers = fixture.tables().catalog_covers_of(&key).await.unwrap();
        covers.iter().filter(|cover| cover.image.url.ends_with(DISCOGS_FRONT)).count()
    };

    fixture.import.refresh_candidate_covers(&key).await.unwrap();
    assert_eq!(offered().await, 0);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 0);

    pick_discogs_server(&fixture, CatalogServer::Official).await;
    fixture.import.refresh_candidate_covers(&key).await.unwrap();
    assert_eq!(offered().await, 1);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
}

/// A candidate linked to a pressing read from the mirror, whose own front is
/// there and whose release the archive lists one picture for, at
/// [`ARCHIVE_PICTURE`]; discogs.com answers for its Discogs release with
/// `status`.
async fn mirrored_picker(
    mirror: &bae_util::test_host::FakeHost,
    status: u16,
) -> (Fixture, crate::CandidateKey) {
    let (fixture, dir) = mirrored_matchable(mirror, 200).await;
    identify(&fixture, &dir).await;
    pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
    let index = serde_json::json!({ "images": [{ "image": ARCHIVE_PICTURE, "thumbnails": {},
        "types": ["Back"], "comment": "", "front": false }] });
    fixture.provider.route("/release/mb-mirrored", 200, index.to_string());
    fixture.provider.route("/release-group/rg-mirrored", 404, "");
    fixture.provider.reroute(DISCOGS_RELEASE, status, "");
    (fixture, crate::CandidateKey::folder(&dir))
}

/// The picture the archive lists for the release of [`mirrored_picker`].
const ARCHIVE_PICTURE: &str = "https://images.example/back.png";

/// The picker of a pressing whose Discogs release discogs.com no longer has
/// offers the other pictures, and no error.
#[tokio::test(flavor = "multi_thread")]
async fn a_picker_of_a_release_discogs_com_no_longer_has_offers_the_other_pictures() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, key) = mirrored_picker(&mirror, 404).await;

    fixture.import.refresh_candidate_covers(&key).await.unwrap();

    let covers = fixture.tables().catalog_covers_of(&key).await.unwrap();
    let offered: Vec<_> = covers.iter().map(|cover| cover.image.url.as_str()).collect();
    assert_eq!(offered, [ARCHIVE_PICTURE]);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_picker_whose_request_for_discogs_pictures_fails_fails() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, key) = mirrored_picker(&mirror, 500).await;

    let refreshed = fixture.import.refresh_candidate_covers(&key).await;

    assert!(
        matches!(
            refreshed,
            Err(crate::ImportError::Catalog(bae_catalogs::CatalogError::Discogs(
                bae_catalogs::discogs::client::DiscogsError::Provider { .. }
            )))
        ),
        "{refreshed:?}"
    );
}
