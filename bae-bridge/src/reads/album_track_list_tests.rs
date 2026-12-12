//! The album page's track list: the release whose tracks it shows, the track
//! it reveals, and the ratings its rows show.

use super::{find_album_track_list, subscribe_album_track_list, AlbumTrackListOfParams};
use crate::types::{BridgeAlbumTrackList, BridgeRevealedTrack, BridgeTrackRating};
use bae_records::test_fixtures::aggregate_ordering::{aggregate_db, release_detail_db};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::{live_db, ALBUM_ID, RELEASE_ID};
use bae_records::test_fixtures::{
    delete_release, person_album_release, test_records, ALBUM_A, RELEASE_A, RELEASE_B, TRACK_A,
    TRACK_B,
};
use bae_store::test_fixtures::query_plan::query_plan;
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;
use bae_views::album_detail::AlbumDetailRequest;

fn request(chosen: Option<&str>, track: Option<&str>) -> AlbumDetailRequest {
    AlbumDetailRequest {
        album_id: ALBUM_A.to_string(),
        chosen_release_id: chosen.map(str::to_string),
        track_id: track.map(str::to_string),
    }
}

async fn list_of(db: &bae_store::Store, request: AlbumDetailRequest) -> BridgeAlbumTrackList {
    find_album_track_list(db, &request).await.unwrap().expect("the album has releases")
}

fn track_ids(list: &BridgeAlbumTrackList) -> Vec<String> {
    list.track_groups
        .iter()
        .flat_map(|group| group.tracks.iter().map(|track| track.id.clone()))
        .collect()
}

/// An album's page reads its track list in one statement, whatever the number
/// of its releases.
#[tokio::test]
async fn the_track_list_is_one_statement() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    let log = db.record_statements_for_test().await.unwrap();

    list_of(&db, request(None, None)).await;

    assert_eq!(log.take().len(), 1);
}

/// A request that names a track shows the release that holds the track and
/// names the track in its track list, and a track the album does not hold
/// reveals nothing and still reads the album.
#[tokio::test]
async fn the_track_list_reveals_the_requested_track() {
    let (db, _temp) = release_detail_db(bae_app_base::SCHEMA).await;

    let held = list_of(&db, request(None, Some(TRACK_B))).await;
    assert_eq!(held.revealed_track, Some(BridgeRevealedTrack { group_index: 0, track_index: 1 }));
    assert!(track_ids(&held).contains(&TRACK_B.to_string()));
    assert_eq!(list_of(&db, request(None, None)).await.revealed_track, None);
    let gone = list_of(&db, request(None, Some("track-of-no-release"))).await;
    assert_eq!(gone.revealed_track, None);
    assert_eq!(track_ids(&gone).len(), 2, "a track the album lacks still shows the tracks");
}

/// A track list is the tracks of the release the request chose, not those of
/// the album's other releases.
#[tokio::test]
async fn the_track_list_is_the_shown_releases() {
    let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
    person_album_release()
        .release(ALBUM_A, RELEASE_B)
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title A")])
        .tracks(RELEASE_B, &[(TRACK_B, "Track Title B")])
        .write(&test_records(&db))
        .await;

    assert_eq!(track_ids(&list_of(&db, request(None, None)).await), [TRACK_A]);
    assert_eq!(track_ids(&list_of(&db, request(Some(RELEASE_B), None)).await), [TRACK_B]);
}

#[tokio::test]
async fn deleting_the_albums_one_release_delivers_absence() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let mut live = subscribe_album_track_list(&db);
    live.requests().set(Some(AlbumDetailRequest::album(ALBUM_ID.to_string()))).unwrap();
    assert!(live.next_inline().await.expect("the query stays open").result.unwrap().is_some());

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("deleting the album's one release reruns the track list")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}

/// A track no one rated shows no stars of this person's.
#[tokio::test]
async fn a_track_no_one_rated_shows_no_stars() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .album(ALBUM_A, "Album Title A", None, &[])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(TRACK_A, "Track A")])
        .write(&test_records(&db))
        .await;

    let list = list_of(&db, request(None, None)).await;

    assert_eq!(list.track_groups[0].tracks[0].rating, BridgeTrackRating::Stars { mine: None });
}

/// The track list finds the person's stars on each of a release's tracks
/// through the ratings' key, without scanning their ratings.
#[tokio::test]
async fn the_track_list_finds_a_tracks_stars_by_the_ratings_key() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let plan = query_plan(
        &db,
        AlbumTrackListOfParams {
            album: ALBUM_A.into(),
            chosen: String::new(),
            track: String::new(),
        },
    )
    .await;
    assert!(
        plan.iter().any(|step| step.starts_with("SEARCH rated USING")
            && step.contains("profile_id=? AND track_id=?")),
        "SQLite does not find a track's stars by the ratings' key: {plan:#?}"
    );
}
