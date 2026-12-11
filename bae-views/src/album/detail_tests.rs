//! These tests check that the album page's head and track list are reads of
//! one statement each, that the track list reveals the requested track, and
//! that each read returns no album after the test deletes the album.

use crate::album_detail::AlbumDetailRequest;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_util::test_channels::HANG_GUARD;

fn request(chosen: Option<&str>, track: Option<&str>) -> AlbumDetailRequest {
    AlbumDetailRequest {
        album_id: ALBUM_A.to_string(),
        chosen_release_id: chosen.map(str::to_string),
        track_id: track.map(str::to_string),
    }
}

/// An album's page reads its head and its track list in one statement each,
/// whatever the number of its releases.
#[tokio::test]
async fn each_read_of_the_album_page_is_one_statement() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let views = crate::LibraryViews::new(db.clone());
    let log = db.record_statements_for_test().await.unwrap();

    let head = views.find_album_head(ALBUM_A).await.unwrap().expect("the album has releases");
    assert_eq!(log.take().len(), 1);
    views
        .find_album_track_list(&request(None, None))
        .await
        .unwrap()
        .expect("the album has releases");
    assert_eq!(log.take().len(), 1);

    assert_eq!(head.album.primary_release_id, RELEASE_Z);
}

/// A request that names a track shows the release that holds the track and
/// names the track in its track list, and a track the album does not hold
/// reveals nothing and still reads the album.
#[tokio::test]
async fn the_track_list_reveals_the_requested_track() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::release_detail_db(crate::TEST_SCHEMA).await;
    let views = crate::LibraryViews::new(db.clone());
    let read = |track_id: Option<&'static str>| {
        let views = views.clone();
        async move {
            views
                .find_album_track_list(&request(None, track_id))
                .await
                .unwrap()
                .expect("the album has releases")
        }
    };

    let held = read(Some(TRACK_B)).await;
    assert_eq!(
        held.revealed_track,
        Some(crate::album_detail::RevealedTrack { group_index: 0, track_index: 1 })
    );
    assert!(held
        .track_groups
        .iter()
        .any(|group| group.tracks.iter().any(|track| track.id == TRACK_B)));
    assert_eq!(read(None).await.revealed_track, None);
    let gone = read(Some("track-of-no-release")).await;
    assert_eq!(gone.revealed_track, None);
    assert_eq!(
        gone.track_groups.iter().map(|group| group.tracks.len()).sum::<usize>(),
        2,
        "a track the album lacks still shows the release's tracks"
    );
}

/// A track list is the tracks of the release the request chose, not those of
/// the album's other releases.
#[tokio::test]
async fn the_track_list_is_the_shown_releases() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await;
    bae_records::test_fixtures::person_album_release()
        .release(ALBUM_A, RELEASE_B)
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title A")])
        .tracks(RELEASE_B, &[(TRACK_B, "Track Title B")])
        .write(&test_records(&db))
        .await;
    let views = crate::LibraryViews::new(db.clone());
    let primary = views.find_album_track_list(&request(None, None)).await.unwrap().unwrap();
    let chosen =
        views.find_album_track_list(&request(Some(RELEASE_B), None)).await.unwrap().unwrap();
    let ids = |list: &crate::album_detail::AlbumTrackList| -> Vec<String> {
        list.track_groups
            .iter()
            .flat_map(|group| group.tracks.iter().map(|track| track.id.clone()))
            .collect()
    };
    assert_eq!(ids(&primary), [TRACK_A]);
    assert_eq!(ids(&chosen), [TRACK_B]);
}

#[tokio::test]
async fn each_read_delivers_absence_after_deletion() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let views = crate::LibraryViews::new(db.clone());
    let mut head = views.subscribe_album_head(Some(ALBUM_ID.to_string()));
    let mut track_list =
        views.subscribe_album_track_list(Some(AlbumDetailRequest::album(ALBUM_ID.to_string())));
    assert!(head.next_inline().await.expect("the query stays open").result.unwrap().is_some());
    assert!(track_list
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .is_some());

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, head.next_inline())
        .await
        .expect("deleting the album's one release reruns the head")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
    let deleted = tokio::time::timeout(HANG_GUARD, track_list.next_inline())
        .await
        .expect("deleting the album's one release reruns the track list")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}
