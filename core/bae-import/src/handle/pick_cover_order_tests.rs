//! The orders in which a pick's cover and another write can land: a check's
//! answer, an edit, a person's cover, and a later run. Each leaves the cover
//! of the pick that stands on the draft, or a fetch that brings it.

use super::*;
use crate::tables::{AnswerPictures, NewImportCandidateVerdict, VerdictPick};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;
use bae_catalogs::remote_image::{
    CoverEntry, CoverLabel, CoverService, CoverStanding, RemoteCover, RemoteImageSet,
};
use bae_catalogs::test_releases::mb_search_json;
use bae_identify::LookupChoiceEdit;
use tokio_util::sync::CancellationToken;

/// The request for the picture that a later list puts ahead of [`COVER`].
const NEWER: &str = "/newer-front.png";

/// The entry of that picture.
fn newer() -> CoverEntry {
    CoverEntry::Picture(RemoteCover {
        image: RemoteImageSet::original(format!("https://images.example{NEWER}")),
        label: CoverLabel::Lead { release_group: false },
        source: CoverService::MusicBrainz,
        standing: CoverStanding::Stated,
    })
}

/// The answer of the check that `dir` is owed: it picks the release the draft
/// is of, or `other`, offering `covers`.
async fn check_answer(
    fixture: &Fixture,
    dir: &Path,
    other: Option<&str>,
    covers: Vec<CoverEntry>,
) -> NewImportCandidateVerdict {
    let content_hash = fixture.content_hash(dir);
    let prep = crate::tables::preparations::stored_preparation(&fixture.tables(), &content_hash)
        .await
        .unwrap()
        .expect("the candidate is prepared");
    let owed =
        fixture.tables().load_picture_check(&content_hash).await.unwrap().expect("a check is owed");
    let mut link =
        prep.link.as_ref().and_then(|link| link.pressing()).expect("a picked release").clone();
    let mut metadata = prep.metadata.clone();
    metadata.cover = None;
    let mut releases = Vec::new();
    if let Some(other) = other {
        let record = LookupRef::new(LookupCatalog::MusicBrainz, other);
        metadata.provenance =
            Some(crate::MetadataProvenance::ExternalRelease { record: record.clone() });
        link = bae_identify::PressingLink { record, partners: Vec::new() };
        let lengths = [fixture.probed_total_ms(dir), 0];
        releases = vec![stored_pressing(other, "rg-other", &lengths)];
    }
    NewImportCandidateVerdict {
        content_hash,
        file_edit_revision: prep.file_edits.revision,
        candidate_key: crate::CandidateKey::folder(dir),
        verdict: prep.identification.expect("an answer").verdict,
        signals: prep.signals.expect("signals"),
        pick: Some(VerdictPick { link, metadata, covers }),
        releases,
        pictures: AnswerPictures::Check { check_id: owed.check_id },
    }
}

/// Store `answer` as a check's and run the fetch it starts, if it starts one.
async fn store_check(
    fixture: &Fixture,
    dir: &Path,
    answer: &NewImportCandidateVerdict,
) -> Option<tokio::task::JoinHandle<()>> {
    let key = crate::CandidateKey::folder(dir);
    let written = fixture.import.save_check_verdict_if_current(&key, answer).await.unwrap();
    let crate::CheckWrite::Stored { cover, .. } = written else {
        panic!("the check lands");
    };
    cover.map(|running| {
        let import = fixture.import.clone();
        bae_util::test_spawn::task(async move {
            import.fetch_pick_cover(running, &CancellationToken::new()).await
        })
    })
}

async fn refused(fixture: &Fixture, dir: &Path, answer: &NewImportCandidateVerdict) -> bool {
    let key = crate::CandidateKey::folder(dir);
    let written = fixture.import.save_check_verdict_if_current(&key, answer).await.unwrap();
    matches!(written, crate::CheckWrite::Refused)
}

async fn ended(fetch: Option<tokio::task::JoinHandle<()>>) {
    tokio::time::timeout(HANG_GUARD, fetch.expect("the check starts a fetch"))
        .await
        .expect("the fetch ends")
        .expect("the fetch does not panic");
}

fn is_newer(cover: &crate::CoverSelection) -> bool {
    is_at(cover, NEWER)
}

/// The covers that the answer a check is owed for offers.
async fn offered(fixture: &Fixture, dir: &Path) -> Vec<CoverEntry> {
    let owed = fixture
        .tables()
        .load_picture_check(&fixture.content_hash(dir))
        .await
        .unwrap()
        .expect("a check is owed");
    owed.pick.expect("the answer picked").covers
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_the_same_covers_leaves_the_fetch_to_bring_its_picture() {
    let fixture = Fixture::new("order-same-list").await;
    let (dir, _key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let fetch = pick_cover(&fixture, &dir).await.expect("a cover to fetch");

    let answer = check_answer(&fixture, &dir, None, fetch.covers.clone()).await;
    assert!(store_check(&fixture, &dir, &answer).await.is_none(), "no other fetch starts");
    assert_eq!(pick_cover(&fixture, &dir).await.expect("still to fetch").fetch_id, fetch.fetch_id);
    fixture.finish_reading().await;

    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await));
}

/// A check's list puts another cover ahead of the one whose picture the draft
/// has: the draft keeps that picture while the new cover downloads, and takes
/// the new one only when it arrives.
async fn another_list_keeps_an_arrived_picture(name: &str, status: u16) {
    let fixture = Fixture::new(name).await;
    let (dir, _key) = matchable(&fixture, 200, cover_png()).await;
    identify(&fixture, &dir).await;
    fixture.provider.route(NEWER, status, cover_png());
    fixture.provider.hold(NEWER);
    let covers = vec![newer(), offered(&fixture, &dir).await.remove(0)];

    let answer = check_answer(&fixture, &dir, None, covers).await;
    let fetch = store_check(&fixture, &dir, &answer).await;
    fixture.provider.wait_for_request(NEWER, 1).await;
    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await), "kept while the fetch runs");
    fixture.provider.release();
    ended(fetch).await;

    let cover = draft_cover(&fixture, &dir).await;
    match status {
        200 => assert!(is_newer(&cover), "{cover:?}"),
        _ => assert!(is_the_catalogs(&cover), "{cover:?}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn another_list_keeps_the_picture_when_its_new_cover_fails() {
    another_list_keeps_an_arrived_picture("order-list-fails", 500).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn another_list_takes_the_new_cover_that_comes_first() {
    another_list_keeps_an_arrived_picture("order-list-first", 200).await;
}

/// The list [B, A], where B fails while A still downloads: A is never asked
/// for again, and its picture goes on the draft, which the new fetch ends
/// after.
#[tokio::test(flavor = "multi_thread")]
async fn a_picture_on_its_way_reaches_a_draft_whose_new_list_has_its_cover() {
    let fixture = Fixture::new("order-list-running").await;
    let (dir, _key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    fixture.provider.route(NEWER, 500, b"server error".to_vec());
    let covers = vec![newer(), offered(&fixture, &dir).await.remove(0)];

    let answer = check_answer(&fixture, &dir, None, covers).await;
    let fetch = store_check(&fixture, &dir, &answer).await;
    fixture.provider.wait_for_request(NEWER, 1).await;
    fixture.provider.release();
    ended(fetch).await;
    drained(&fixture).await;

    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await));
    assert!(matches!(
        pick_cover(&fixture, &dir).await.map(|pick| pick.state),
        Some(PickCoverState::Failed { .. })
    ));
}

/// The same for the picture of a Discogs release whose pictures a mirror
/// didn't list, which the draft has or is getting: its entry of the list
/// names the page, and its address does not.
async fn another_list_keeps_an_unlisted_page_s_picture(running: bool) {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    if running {
        fixture.provider.hold(DISCOGS_FRONT);
        fixture.start_explicit_lookup(&dir);
        fixture.provider.wait_for_request(DISCOGS_FRONT, 1).await;
    } else {
        identify(&fixture, &dir).await;
    }
    let unlisted = offered(&fixture, &dir)
        .await
        .into_iter()
        .find(|entry| matches!(entry, CoverEntry::UnlistedDiscogs(_)))
        .expect("the mirror lists no pictures of the Discogs release");
    fixture.provider.route(NEWER, 500, b"server error".to_vec());

    let answer = check_answer(&fixture, &dir, None, vec![newer(), unlisted]).await;
    let fetch = store_check(&fixture, &dir, &answer).await;
    fixture.provider.wait_for_request(NEWER, 1).await;
    fixture.provider.release();
    ended(fetch).await;
    drained(&fixture).await;

    let cover = draft_cover(&fixture, &dir).await;
    assert!(is_at(&cover, DISCOGS_FRONT), "{cover:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn another_list_keeps_an_unlisted_page_s_arrived_picture() {
    another_list_keeps_an_unlisted_page_s_picture(false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn another_list_takes_an_unlisted_page_s_picture_on_its_way() {
    another_list_keeps_an_unlisted_page_s_picture(true).await;
}

/// A check that picks another release counts that release's covers alone,
/// whether the first pick's picture had arrived or not.
async fn a_check_of_another_release(name: &str, arrived: bool) {
    let fixture = Fixture::new(name).await;
    let (dir, _key) = matchable(&fixture, 200, cover_png()).await;
    if arrived {
        identify(&fixture, &dir).await;
    } else {
        identify_with_cover_held(&fixture, &dir).await;
    }
    fixture.provider.route(NEWER, 500, b"server error".to_vec());

    let answer = check_answer(&fixture, &dir, Some("mb-other"), vec![newer()]).await;
    let fetch = store_check(&fixture, &dir, &answer).await;
    fixture.provider.wait_for_request(NEWER, 1).await;
    fixture.provider.release();
    ended(fetch).await;
    drained(&fixture).await;

    let cover = draft_cover(&fixture, &dir).await;
    assert!(is_the_folders_own(&cover), "{cover:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_another_release_drops_the_picture_that_arrived() {
    a_check_of_another_release("order-other-arrived", true).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_another_release_drops_the_picture_on_its_way() {
    a_check_of_another_release("order-other-running", false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_during_the_download_refuses_the_check_and_keeps_the_fetch() {
    let fixture = Fixture::new("order-edit").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let answer = check_answer(&fixture, &dir, None, vec![newer()]).await;

    let title = crate::DraftFieldEdit::Text {
        field: crate::CandidateEditField::AlbumTitle,
        value: "Retitled".to_string(),
    };
    fixture.import.set_candidate_edit_field(&key, title).await.unwrap();

    assert!(refused(&fixture, &dir, &answer).await);
    fixture.finish_reading().await;
    assert!(is_the_catalogs(&draft_cover(&fixture, &dir).await));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cover_chosen_during_the_download_ends_the_fetch_and_the_check() {
    let fixture = Fixture::new("order-chosen").await;
    let (dir, key) = matchable(&fixture, 200, cover_png()).await;
    identify_with_cover_held(&fixture, &dir).await;
    let answer = check_answer(&fixture, &dir, None, vec![newer()]).await;

    let folders = crate::CoverSelection::Local(FOLDERS_OWN.to_string());
    fixture.import.set_candidate_cover(&key, folders).await.unwrap();

    assert!(refused(&fixture, &dir, &answer).await);
    assert_eq!(pick_cover(&fixture, &dir).await, None);
    fixture.finish_reading().await;
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
}

/// What a later run, admitted while the first pick's cover downloads, comes
/// to.
#[derive(Debug, Clone, Copy, PartialEq)]
enum LaterRun {
    PicksTheSame,
    PicksAnother,
    PicksNothing,
    Fails,
    Cancelled,
}

/// What was asked of the first pick's import.
#[derive(Debug, Clone, Copy, PartialEq)]
enum FirstImport {
    /// "Import automatically when identified" is on.
    Automatic,
    /// The person asked for Import before the later run.
    Asked,
}

/// Wait until nothing identifies `key`.
async fn identification_over(fixture: &Fixture, key: &crate::CandidateKey) {
    fixture
        .await_facts(|facts| facts.get(key).is_none_or(|facts| facts.identification.is_none()))
        .await;
}

/// Ask `dir`'s later run to leave the disc ID out, so that it searches by the
/// draft's title.
async fn search_by_title(fixture: &Fixture, dir: &Path) {
    fixture
        .identification()
        .pane_edit_lookup_choices(
            crate::CandidateKey::folder(dir),
            LookupChoiceEdit::SetDiscIdExcluded { excluded: true },
        )
        .await
        .unwrap();
}

/// [`matchable`] of a folder with no picture, whose first answer of each run
/// is final.
async fn unpictured_matchable(fixture: &Fixture) -> (PathBuf, crate::CandidateKey) {
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.route_disc_id_match(&dir, "mb-cover", "rg-cover", 2);
    fixture.provider.route(COVER, 200, cover_png());
    fixture.scan(1).await;
    let key = crate::CandidateKey::folder(&dir);
    (dir, key)
}

/// A later run whose answer is final. The first pick's fetch goes on and imports nothing; where the
/// candidate keeps that pick, the draft gets its cover, and where the run
/// picks another release, that release's.
async fn a_later_run_during_the_download(run: LaterRun, first_import: FirstImport) {
    let fixture = Fixture::importing(&format!("order-later-{run:?}-{first_import:?}")).await;
    let (dir, key) = unpictured_matchable(&fixture).await;
    fixture.set_import_when_identified(first_import == FirstImport::Automatic).await;
    // The first run asks by the disc ID alone; a later one that leaves it out
    // waits here when it is to be cancelled.
    let held: &[&str] = match run {
        LaterRun::Cancelled => &[COVER, "/release?"],
        _ => &[COVER],
    };
    fixture.provider.hold_each(held);
    fixture.start_explicit_lookup(&dir);
    fixture.provider.wait_for_request(COVER, 1).await;
    let first = pick_cover(&fixture, &dir).await.expect("a cover to fetch");
    let mut events = fixture.import.every_event();
    if first_import == FirstImport::Asked {
        assert_eq!(
            fixture.import.start_import(&key).await.unwrap(),
            crate::ImportStart::WhenPickReady
        );
    }

    match run {
        LaterRun::PicksTheSame => {
            fixture.start_explicit_lookup(&dir);
            fixture
                .await_state(&dir, |row| {
                    row.pick_cover.as_ref().is_some_and(|pick| pick.fetch_id != first.fetch_id)
                })
                .await;
        }
        LaterRun::PicksAnother => {
            fixture.provider.route("/release?", 200, mb_search_json("mb-other", "rg-other"));
            let lengths = [fixture.probed_total_ms(&dir), 0];
            let release = mb_release_json("mb-other", "rg-other", &lengths);
            fixture.provider.route("/release/mb-other?", 200, release);
            fixture.provider.route("/release-group/rg-other/front", 200, cover_png());
            search_by_title(&fixture, &dir).await;
            fixture
                .await_state(&dir, |row| format!("{:?}", row.release_link).contains("mb-other"))
                .await;
        }
        LaterRun::PicksNothing => {
            fixture.provider.route("/release?", 200, r#"{"releases":[]}"#);
            search_by_title(&fixture, &dir).await;
            fixture.provider.wait_for_request("/release?", 1).await;
            identification_over(&fixture, &key).await;
        }
        LaterRun::Fails => {
            fixture.provider.route("/release?", 500, b"server error".to_vec());
            search_by_title(&fixture, &dir).await;
            fixture.provider.wait_for_request("/release?", 1).await;
            identification_over(&fixture, &key).await;
        }
        LaterRun::Cancelled => {
            search_by_title(&fixture, &dir).await;
            fixture.provider.wait_for_request("/release?", 1).await;
            fixture.identification().cancel(vec![key.clone()]).await.unwrap();
            identification_over(&fixture, &key).await;
        }
    }
    // The later run's own answer is the one that may import.
    fixture.set_import_when_identified(false).await;
    fixture.finish_reading().await;

    let cover = draft_cover(&fixture, &dir).await;
    match run {
        LaterRun::PicksAnother => {
            assert!(is_at(&cover, "/release-group/rg-other/front"), "{cover:?}")
        }
        _ => assert!(is_the_catalogs(&cover), "{run:?}: {cover:?}"),
    }
    assert_eq!(pick_cover(&fixture, &dir).await, None);
    assert_no_import(&fixture, &mut events, &key, "a later run was admitted").await;
}

macro_rules! later_runs {
    ($($name:ident: $run:ident, $first:ident;)*) => {$(
        #[tokio::test(flavor = "multi_thread")]
        async fn $name() {
            a_later_run_during_the_download(LaterRun::$run, FirstImport::$first).await;
        }
    )*};
}

later_runs! {
    a_later_run_of_the_same_release_imports_nothing_by_itself: PicksTheSame, Automatic;
    a_later_run_of_the_same_release_drops_the_asked_import: PicksTheSame, Asked;
    a_later_run_of_another_release_takes_its_cover: PicksAnother, Automatic;
    a_later_run_of_another_release_drops_the_asked_import: PicksAnother, Asked;
    a_later_run_with_no_pick_keeps_the_first_cover: PicksNothing, Automatic;
    a_later_run_with_no_pick_drops_the_asked_import: PicksNothing, Asked;
    a_later_run_that_fails_keeps_the_first_cover: Fails, Automatic;
    a_later_run_that_fails_drops_the_asked_import: Fails, Asked;
    a_cancelled_later_run_keeps_the_first_cover: Cancelled, Automatic;
    a_cancelled_later_run_drops_the_asked_import: Cancelled, Asked;
}

/// An Import asked while a later run is under way waits for the first pick's
/// cover, and ends that run, whose answer would replace what was asked for.
/// Import of a selection refuses a release being identified.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_asked_during_a_later_run_ends_it_and_waits_for_the_cover() {
    let fixture = Fixture::importing("order-asked-during-later-run").await;
    let (dir, key) = unpictured_matchable(&fixture).await;
    fixture.provider.hold_each(&[COVER, "/release?"]);
    fixture.start_explicit_lookup(&dir);
    fixture.provider.wait_for_request(COVER, 1).await;
    search_by_title(&fixture, &dir).await;
    fixture.provider.wait_for_request("/release?", 1).await;
    let mut events = fixture.import.every_event();

    assert!(matches!(
        fixture.import.import_selected(&key).await,
        Err(crate::ImportError::CandidateBeingIdentified)
    ));
    assert_eq!(fixture.import.start_import(&key).await.unwrap(), crate::ImportStart::WhenPickReady);
    identification_over(&fixture, &key).await;
    fixture.provider.release();

    assert!(matches!(
        imported_cover(&fixture, &mut events, &key).await,
        Some(bae_records::CoverSource::Original)
    ));
    drained(&fixture).await;
}
