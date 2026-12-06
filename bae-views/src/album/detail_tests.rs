//! These tests check that the album page's head, release choices and track
//! list are three reads of one statement each, that the choices show the
//! release the request chose, the one that holds its track or the primary
//! one, that the track list reveals the requested track, and that each read
//! returns no album after the test deletes the album.

use super::*;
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

/// An album's page reads its head, its release choices and its track list in
/// one statement each, whatever the number of its releases.
#[tokio::test]
async fn each_read_of_the_album_page_is_one_statement() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let views = crate::LibraryViews::new(db.clone());
    let log = db.record_statements_for_test().await.unwrap();

    let head = views.find_album_head(ALBUM_A).await.unwrap().expect("the album has releases");
    assert_eq!(log.take().len(), 1);
    let choices = views
        .find_album_release_choices(&request(None, None))
        .await
        .unwrap()
        .expect("the album has releases");
    assert_eq!(log.take().len(), 1);
    views
        .find_album_track_list(&request(None, None))
        .await
        .unwrap()
        .expect("the album has releases");
    assert_eq!(log.take().len(), 1);

    assert_eq!(head.album.release_ids.len(), 3, "the album has three releases");
    assert_eq!(head.album.primary_release_id, RELEASE_Z);
    assert_eq!(choices.releases.len(), 3);
    assert!(choices.shows_release_choices, "an album of three releases offers a choice");
}

/// An album of one release offers no choice between releases.
#[tokio::test]
async fn an_album_of_one_release_shows_no_release_choices() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let choices = crate::LibraryViews::new(db.clone())
        .find_album_release_choices(&AlbumDetailRequest::album(ALBUM_ID.to_string()))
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
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let mut live = crate::LibraryViews::new(db.clone())
        .subscribe_album_release_choices(Some(request(Some(RELEASE_B), None)));
    let requests = live.requests();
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

/// The release read follows the release the request chose, or the primary
/// one.
#[tokio::test]
async fn the_release_read_shows_the_shown_release() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let mut live = crate::LibraryViews::new(db.clone())
        .subscribe_album_release(Some(request(Some(RELEASE_B), None)));
    let requests = live.requests();
    let shown = |projection: crate::ReleaseDetailProjection| {
        crate::release::resolve_album_release_projection(projection)
            .expect("the album has releases")
            .summary
            .id
    };
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(shown(first), RELEASE_B);

    requests.set(Some(request(None, None))).unwrap();
    let primary = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a new request reruns the query")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(shown(primary), RELEASE_Z);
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
    let mut choices = views
        .subscribe_album_release_choices(Some(AlbumDetailRequest::album(ALBUM_ID.to_string())));
    let mut track_list =
        views.subscribe_album_track_list(Some(AlbumDetailRequest::album(ALBUM_ID.to_string())));
    let mut release =
        views.subscribe_album_release(Some(AlbumDetailRequest::album(ALBUM_ID.to_string())));
    assert!(head.next_inline().await.expect("the query stays open").result.unwrap().is_some());
    assert!(choices.next_inline().await.expect("the query stays open").result.unwrap().is_some());
    assert!(track_list
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .is_some());

    assert!(release
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .context
        .is_some());

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, head.next_inline())
        .await
        .expect("deleting the album's one release reruns the head")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
    let deleted = tokio::time::timeout(HANG_GUARD, choices.next_inline())
        .await
        .expect("deleting the album's one release reruns the choices")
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
    let deleted = tokio::time::timeout(HANG_GUARD, release.next_inline())
        .await
        .expect("deleting the album's one release reruns the release")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.context.is_none());
}
