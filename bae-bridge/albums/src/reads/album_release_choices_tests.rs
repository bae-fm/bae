//! The releases the album page's picker lists: which release it shows, the
//! name it gives each, whether the album offers a choice and which release
//! holds the current track.

use super::{find_album_release_choices, subscribe_album_release_choices};
use crate::reads::album_release::find_album_release;
use crate::types::BridgeAlbumDetailRequest;
use bae_records::test_fixtures::aggregate_ordering::aggregate_db;
use bae_records::test_fixtures::live_query::{live_db, ALBUM_ID, RELEASE_ID};
use bae_records::test_fixtures::{
    delete_release, person_album_release, test_records, ALBUM_A, PERSON_PRIMARY, RELEASE_A,
    RELEASE_B, RELEASE_Z, TRACK_A, TRACK_B, TRACK_ROLE_A,
};
use bae_util::test_channels::HANG_GUARD;

/// An album beside `ALBUM_A`, for a current track the page's album lacks.
const OTHER_ALBUM: &str = "3f1d9c52-7a0e-4b8e-9d55-2c6a1e4b7f10";

fn request(chosen: Option<&str>, track: Option<&str>) -> BridgeAlbumDetailRequest {
    BridgeAlbumDetailRequest {
        album_id: ALBUM_A.to_string(),
        chosen_release_id: chosen.map(str::to_string),
        track_id: track.map(str::to_string),
    }
}

/// The album page reads its release choices in one statement, whatever the
/// number of the album's releases.
#[tokio::test]
async fn the_release_choices_are_one_statement() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    let log = db.record_statements_for_test().await.unwrap();

    let choices = find_album_release_choices(&db, &request(None, None))
        .await
        .unwrap()
        .expect("the album has releases");

    assert_eq!(log.take().len(), 1);
    assert_eq!(choices.releases.len(), 3);
    assert!(choices.shows_release_choices, "an album of three releases offers a choice");
}

/// An album of one release offers no choice between releases.
#[tokio::test]
async fn an_album_of_one_release_shows_no_release_choices() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let choices =
        find_album_release_choices(&db, &BridgeAlbumDetailRequest::album(ALBUM_ID.to_string()))
            .await
            .unwrap()
            .expect("the album has a release");
    assert_eq!(choices.releases.len(), 1);
    assert!(!choices.shows_release_choices);
}

/// The album page shows the release its request chose while the album holds
/// it, and the primary release otherwise, with the release's place in the
/// album's order and whether it can become the primary release.
#[tokio::test]
async fn the_choices_show_the_chosen_release_or_the_primary_one() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    let mut live = subscribe_album_release_choices(&db);
    let requests = live.requests();
    requests.set(Some(request(Some(RELEASE_B), None))).unwrap();
    let chosen = live.next_inline().await.expect("the query stays open").result.unwrap().unwrap();
    assert_eq!(chosen.shown_release_index, 2, "the album orders its releases Z, A, B");
    assert_eq!(chosen.releases[2].id, RELEASE_B);
    assert!(chosen.shown_release_can_become_primary);

    requests.set(Some(request(Some("release-of-no-album"), None))).unwrap();
    let primary = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a new request reruns the query")
        .expect("the query stays open")
        .result
        .unwrap()
        .unwrap();
    assert_eq!(primary.shown_release_index, 0);
    assert_eq!(primary.releases[0].id, RELEASE_Z);
    assert!(!primary.shown_release_can_become_primary);
}

/// A release the library does not hold gives no choices, and the choices a
/// read follows go when the album's last release is deleted.
#[tokio::test]
async fn deleting_the_albums_one_release_delivers_absence() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let mut live = subscribe_album_release_choices(&db);
    live.requests().set(Some(BridgeAlbumDetailRequest::album(ALBUM_ID.to_string()))).unwrap();
    assert!(live.next_inline().await.expect("the query stays open").result.unwrap().is_some());

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("deleting the album's one release reruns the choices")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}

fn numbered(name: &crate::types::BridgeReleaseName) -> i64 {
    match name {
        crate::types::BridgeReleaseName::Numbered { number } => *number,
        other => panic!("a release with no name, year or media shows its number: {other:?}"),
    }
}

/// A release's number is its place among its album's releases, counted from
/// 1 by album order and then id, on the album page and on each release's
/// page alike, and moving a release first renumbers them.
#[tokio::test]
async fn a_releases_number_is_its_place_in_its_album() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    // Places 0, 1, 1: the two at place 1 go by id.
    let expected = [
        ("8aa66d48-65a0-42e4-8c1d-e7481e8c1861", 1),
        ("0252dedb-ee39-4547-8803-438dbeb57a64", 2),
        ("64e79a1f-404a-4c34-809a-a3cb44bf1942", 3),
    ];
    let check = |expected: Vec<(&'static str, i64)>| {
        let db = db.clone();
        async move {
            let album = find_album_release_choices(&db, &request(None, None))
                .await
                .unwrap()
                .expect("the album has releases");
            for (release_id, number) in &expected {
                let on_album_page = album
                    .releases
                    .iter()
                    .find(|release| release.id == *release_id)
                    .expect("the album page lists the release");
                assert_eq!(numbered(&on_album_page.name), *number, "{release_id} on the album");
                let on_release_page = find_album_release(&db, &request(Some(release_id), None))
                    .await
                    .unwrap()
                    .expect("the release exists");
                assert_eq!(on_release_page.id, *release_id);
                assert_eq!(numbered(&on_release_page.name), *number, "{release_id} on its page");
            }
        }
    };
    check(expected.to_vec()).await;

    // The last release moves first: the others follow it.
    test_records(&db).set_album_primary_release(ALBUM_A, expected[2].0).await.unwrap();
    check(vec![(expected[2].0, 1), (expected[0].0, 2), (expected[1].0, 3)]).await;
}

/// Which releases hold the current track, in the album's order, from the
/// next answer of `live`.
async fn holds_current_track(
    live: &mut coven::ReconfigurableLiveQuery<
        Option<BridgeAlbumDetailRequest>,
        Option<crate::types::BridgeAlbumReleaseChoices>,
        bae_store::DbError,
    >,
) -> Vec<(String, bool)> {
    let choices = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("each change of the current track reruns the choices")
        .expect("the query stays open")
        .result
        .unwrap()
        .expect("the album has releases");
    choices.releases.into_iter().map(|release| (release.id, release.holds_current_track)).collect()
}

/// The release that holds the track playback names says so, and the mark
/// follows playback to another release's track. No release is marked while
/// the track is another album's, or once playback stops.
#[tokio::test]
async fn the_release_of_the_current_track_holds_it() {
    use bae_playback::tables::PlaybackNowRow;
    use bae_playback::{PlaybackChange, PlaybackPauseReason, PlaybackState, PlayingTrack};
    let (db, _temp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    person_album_release()
        .release(ALBUM_A, RELEASE_B)
        .tracks(RELEASE_A, &[(TRACK_A, "Opening")])
        .tracks(RELEASE_B, &[(TRACK_B, "Opening")])
        .album(OTHER_ALBUM, "Album Title B", None, &[PERSON_PRIMARY])
        .release(OTHER_ALBUM, RELEASE_Z)
        .tracks(RELEASE_Z, &[(TRACK_ROLE_A, "Opening")])
        .write(&test_records(&db))
        .await;
    let mut playback = PlaybackNowRow::new(db.clone()).await.unwrap();
    let mut live = subscribe_album_release_choices(&db);
    live.requests().set(Some(request(None, None))).unwrap();
    let holding = |a: bool, b: bool| vec![(RELEASE_A.to_string(), a), (RELEASE_B.to_string(), b)];
    assert_eq!(holds_current_track(&mut live).await, holding(false, false));
    let track = |id: &str| PlayingTrack { track_id: id.to_string(), duration_ms: None };
    let playing = PlaybackState::Playing { track: track(TRACK_A) };
    playback.apply(&PlaybackChange::State(playing)).await.unwrap();
    assert_eq!(holds_current_track(&mut live).await, holding(true, false));

    let paused =
        PlaybackState::Paused { track: track(TRACK_B), reason: PlaybackPauseReason::Manual };
    playback.apply(&PlaybackChange::State(paused)).await.unwrap();
    assert_eq!(holds_current_track(&mut live).await, holding(false, true));

    let elsewhere = PlaybackState::Playing { track: track(TRACK_ROLE_A) };
    playback.apply(&PlaybackChange::State(elsewhere)).await.unwrap();
    assert_eq!(holds_current_track(&mut live).await, holding(false, false));

    let playing = PlaybackState::Playing { track: track(TRACK_A) };
    playback.apply(&PlaybackChange::State(playing)).await.unwrap();
    assert_eq!(holds_current_track(&mut live).await, holding(true, false));

    playback.apply(&PlaybackChange::State(PlaybackState::Stopped)).await.unwrap();
    assert_eq!(holds_current_track(&mut live).await, holding(false, false));
}
