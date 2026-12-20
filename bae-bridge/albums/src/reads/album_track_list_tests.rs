//! The album page's track list: the release whose tracks it shows, the track
//! it reveals, and the ratings its rows show.

use super::{find_album_track_list, subscribe_album_track_list, AlbumTrackListOfParams};
use crate::types::BridgeAlbumDetailRequest;
use crate::types::{BridgeAlbumTrackList, BridgeTrackColumnPlace, BridgeTrackRating};
use bae_records::test_fixtures::aggregate_ordering::{aggregate_db, release_detail_db};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::{live_db, ALBUM_ID, RELEASE_ID};
use bae_records::test_fixtures::{
    delete_release, person_album_release, test_records, ALBUM_A, RELEASE_A, RELEASE_B, TRACK_A,
    TRACK_B,
};
use bae_store::test_fixtures::query_plan::query_plan;
use bae_store::test_fixtures::temp_db;
use bae_types::mediums::ReleaseMedium;
use bae_types::pressing::Medium;
use bae_util::test_channels::HANG_GUARD;
use std::num::NonZeroU8;

fn request(chosen: Option<&str>, track: Option<&str>) -> BridgeAlbumDetailRequest {
    BridgeAlbumDetailRequest {
        album_id: ALBUM_A.to_string(),
        chosen_release_id: chosen.map(str::to_string),
        track_id: track.map(str::to_string),
    }
}

async fn list_of(db: &bae_store::Store, request: BridgeAlbumDetailRequest) -> BridgeAlbumTrackList {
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
    assert_eq!(held.revealed_item_index, Some(1));
    assert_eq!(held.revealed_place, Some(BridgeTrackColumnPlace { group: 0, column: 0, row: 1 }));
    assert!(track_ids(&held).contains(&TRACK_B.to_string()));
    let unnamed = list_of(&db, request(None, None)).await;
    assert_eq!(unnamed.revealed_item_index, None);
    assert_eq!(unnamed.revealed_place, None);
    let gone = list_of(&db, request(None, Some("track-of-no-release"))).await;
    assert_eq!(gone.revealed_item_index, None);
    assert_eq!(gone.revealed_place, None);
    assert_eq!(track_ids(&gone).len(), 2, "a track the album lacks still shows the tracks");
}

#[tokio::test]
async fn a_reveal_in_the_second_side_counts_headings_and_side_times() {
    let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
    person_album_release()
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title A"), (TRACK_B, "Track Title B")])
        .edit(|rows| {
            rows.mediums[0].medium =
                ReleaseMedium { carrier: Some(Medium::Vinyl), sides: NonZeroU8::new(2).unwrap() };
            rows.tracks[0].duration_ms = 60_000;
            rows.tracks[1].side = NonZeroU8::new(2).unwrap();
            rows.tracks[1].track_number = std::num::NonZeroU32::MIN;
        })
        .write(&test_records(&db))
        .await;

    let list = list_of(&db, request(None, Some(TRACK_B))).await;
    assert_eq!(list.revealed_item_index, Some(4));
    assert_eq!(list.revealed_place, Some(BridgeTrackColumnPlace { group: 1, column: 0, row: 0 }));
    assert!(list.track_groups.iter().all(|group| group.heading.is_some()));
    assert!(list.track_groups[0].total_duration.is_some());
}

/// A requested track that a group's second column lists gets that column and
/// its row there, counted from the column's first track.
#[tokio::test]
async fn a_reveal_in_the_second_column_names_the_column_and_its_row() {
    let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
    let ids: Vec<String> =
        (1..=10).map(|number| format!("00000000-0000-4000-8000-{number:012}")).collect();
    let titles: Vec<String> = (1..=10).map(|number| format!("Track Title {number}")).collect();
    let tracks: Vec<(&str, &str)> =
        ids.iter().map(String::as_str).zip(titles.iter().map(String::as_str)).collect();
    person_album_release().tracks(RELEASE_A, &tracks).write(&test_records(&db)).await;

    let list = list_of(&db, request(None, Some(&ids[7]))).await;

    assert_eq!(list.track_groups[0].second_column_start, Some(5));
    assert_eq!(list.revealed_place, Some(BridgeTrackColumnPlace { group: 0, column: 1, row: 2 }));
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
    live.requests().set(Some(BridgeAlbumDetailRequest::album(ALBUM_ID.to_string()))).unwrap();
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

/// The row of the track playback names carries what playback does with it, and
/// the list reads again as playback loads, plays, moves to another track,
/// pauses and stops.
#[tokio::test]
async fn the_current_tracks_row_follows_playback() {
    use bae_bridge_shared::BridgeCurrentTrackState::{Loading, Paused, Playing};
    use bae_playback::tables::PlaybackNowRow;
    use bae_playback::{
        LoadingTrack, PlaybackChange, PlaybackPauseReason, PlaybackState, PlayingTrack,
    };
    let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
    person_album_release()
        .tracks(RELEASE_A, &[(TRACK_A, "Opening"), (TRACK_B, "Closing")])
        .write(&test_records(&db))
        .await;
    let mut live = subscribe_album_track_list(&db);
    live.requests().set(Some(request(None, None))).unwrap();
    let mut next_marks = async || {
        let list = tokio::time::timeout(HANG_GUARD, live.next_inline())
            .await
            .expect("each change of playback reruns the track list")
            .expect("the query stays open")
            .result
            .unwrap()
            .expect("the album has releases");
        list.track_groups
            .iter()
            .flat_map(|group| group.tracks.iter().map(|track| track.current))
            .collect::<Vec<_>>()
    };
    assert_eq!(next_marks().await, [None, None], "a stopped library marks no row");

    let playback = PlaybackNowRow::new(db.clone());
    let track = |id: &str| PlayingTrack { track_id: id.to_string(), duration_ms: None };
    for (state, marks) in [
        (
            PlaybackState::Loading {
                track: LoadingTrack::Unprepared(TRACK_A.to_string()),
                waits_on_storage: false,
            },
            [Some(Loading), None],
        ),
        (PlaybackState::Playing { track: track(TRACK_A) }, [Some(Playing), None]),
        (PlaybackState::Playing { track: track(TRACK_B) }, [None, Some(Playing)]),
        (
            PlaybackState::Paused { track: track(TRACK_B), reason: PlaybackPauseReason::Manual },
            [None, Some(Paused)],
        ),
        (PlaybackState::Stopped, [None, None]),
    ] {
        playback.apply(&PlaybackChange::State(state.clone())).await.unwrap();
        assert_eq!(next_marks().await, marks, "{state:?}");
    }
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

/// The rows of the release's tracks show their titles and positions.
#[tokio::test]
async fn the_track_list_shows_each_tracks_title_and_position() {
    let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
    person_album_release()
        .tracks(RELEASE_A, &[(TRACK_A, "Opening"), (TRACK_B, "Closing")])
        .write(&test_records(&db))
        .await;

    let list = list_of(&db, request(None, None)).await;

    let rows: Vec<(&str, &str)> = list
        .track_groups
        .iter()
        .flat_map(|group| &group.tracks)
        .map(|track| (track.title.as_str(), track.position_text.as_str()))
        .collect();
    assert_eq!(rows, [("Opening", "1"), ("Closing", "2")]);
}

/// A compilation's rows each carry their own artist (the header names none); a
/// single-artist album's rows carry no display artist (they would only repeat
/// the header).
macro_rules! a_row_names_its_artist_only_on_a_compilation {
    ($($name:ident: $compilation:expr => $shown:expr;)*) => {$(
        #[tokio::test]
        async fn $name() {
            let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
            person_album_release()
                .artist(GUEST, "Guest Performer")
                .tracks(RELEASE_A, &[(TRACK_A, "Track Title A")])
                .track_credits(TRACK_A, &[GUEST])
                .edit(|rows| rows.albums[0].is_compilation = $compilation)
                .write(&test_records(&db))
                .await;

            let list = list_of(&db, request(None, None)).await;

            let shown = list.track_groups[0].tracks[0].display_artist.as_ref();
            assert_eq!(shown.map(|line| line.plain_text()), $shown);
        }
    )*};
}

const GUEST: &str = "75c512c4-41b6-438d-89a6-d5929fa0697d";

a_row_names_its_artist_only_on_a_compilation! {
    a_compilation_row_shows_its_own_artist: true => Some("Guest Performer".to_string());
    a_single_artist_album_row_shows_no_artist: false => None;
}
