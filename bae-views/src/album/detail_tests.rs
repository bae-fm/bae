//! These tests check that the album page's detail read reads every release in
//! one statement, shows the release its request chose or the primary one, and
//! returns no album after the test deletes the album.

use super::*;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_util::test_channels::HANG_GUARD;

/// An album's page reads its album with its credits and ratings, and its
/// releases with their track ratings. The two statements hold for any number
/// of releases.
#[tokio::test]
async fn album_detail_reads_every_release_in_one_statement() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let log = db.record_statements_for_test().await.unwrap();
    let detail = crate::LibraryViews::new(db.clone())
        .find_album_detail(bae_records::test_fixtures::ALBUM_A)
        .await
        .unwrap()
        .expect("the album has releases");
    assert_eq!(detail.releases.len(), 3, "the album has three releases");
    assert!(detail.shows_release_choices, "an album of three releases offers a choice");
    let statements = log.take();
    assert_eq!(statements.len(), 2, "{statements:?}");
}

/// An album of one release offers no choice between releases.
#[tokio::test]
async fn an_album_of_one_release_shows_no_release_choices() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let detail = crate::LibraryViews::new(db.clone())
        .find_album_detail(ALBUM_ID)
        .await
        .unwrap()
        .expect("the album has a release");
    assert_eq!(detail.releases.len(), 1);
    assert!(!detail.shows_release_choices);
}

/// The album page shows the release its request chose while the album holds
/// it, and the primary release otherwise, with the release's place in the
/// album's order and whether it can become the primary release.
#[tokio::test]
async fn album_detail_shows_the_chosen_release_or_the_primary_one() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let mut live = crate::LibraryViews::new(db.clone()).subscribe_album_detail(Some(
        crate::album_detail::AlbumDetailRequest {
            album_id: bae_records::test_fixtures::ALBUM_A.to_string(),
            chosen_release_id: Some(bae_records::test_fixtures::RELEASE_B.to_string()),
            track_id: None,
        },
    ));
    let requests = live.requests();
    let chosen =
        live.next_inline().await.expect("the query stays open").result.unwrap().detail.unwrap();
    assert_eq!(chosen.shown_release_index, 2, "the album orders its releases Z, A, B");
    assert!(chosen.shown_release_can_become_primary);

    requests
        .set(Some(crate::album_detail::AlbumDetailRequest {
            album_id: bae_records::test_fixtures::ALBUM_A.to_string(),
            chosen_release_id: Some("release-of-no-album".to_string()),
            track_id: None,
        }))
        .unwrap();
    let primary = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a new request reruns the query")
        .expect("the query stays open")
        .result
        .unwrap()
        .detail
        .unwrap();
    assert_eq!(primary.shown_release_index, 0);
    assert_eq!(primary.primary_release_id, bae_records::test_fixtures::RELEASE_Z);
    assert!(!primary.shown_release_can_become_primary);

    let resolved =
        resolve_album_detail_projection(AlbumDetailProjection { detail: Some(chosen) }).unwrap();
    assert_eq!(resolved.shown_release.summary.id, bae_records::test_fixtures::RELEASE_B);
}

/// A request that names a track gives the track's index among the items of
/// the shown release's track list, and fails when the shown release does not
/// hold the track.
#[tokio::test]
async fn album_detail_gives_the_item_of_the_requested_track() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::release_detail_db(crate::TEST_SCHEMA).await;
    let subscribe = |chosen_release_id: &str, track_id: Option<&str>| {
        crate::LibraryViews::new(db.clone()).subscribe_album_detail(Some(
            crate::album_detail::AlbumDetailRequest {
                album_id: bae_records::test_fixtures::ALBUM_A.to_string(),
                chosen_release_id: Some(chosen_release_id.to_string()),
                track_id: track_id.map(str::to_string),
            },
        ))
    };
    let resolved = |raw: crate::DbAlbumDetail| {
        resolve_album_detail_projection(AlbumDetailProjection { detail: Some(raw) }).unwrap()
    };
    let release_a = bae_records::test_fixtures::RELEASE_A;
    let track_b = bae_records::test_fixtures::TRACK_B;

    let mut held = subscribe(release_a, Some(track_b));
    let shown = resolved(held.next_inline().await.unwrap().result.unwrap().detail.unwrap());
    assert_eq!(shown.revealed_track_item, Some(1));

    let mut none = subscribe(release_a, None);
    let shown = resolved(none.next_inline().await.unwrap().result.unwrap().detail.unwrap());
    assert_eq!(shown.revealed_track_item, None);

    let mut unheld = subscribe(release_a, Some("track-of-no-release"));
    assert!(
        unheld.next_inline().await.unwrap().result.is_err(),
        "a track the shown release does not hold fails the read, not opens the page at its top"
    );
}

#[tokio::test]
async fn album_detail_subscription_delivers_absence_after_deletion() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let mut live = crate::LibraryViews::new(db.clone()).subscribe_album_detail(Some(
        crate::album_detail::AlbumDetailRequest::album(ALBUM_ID.to_string()),
    ));
    assert!(live
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .detail
        .is_some());

    delete_release(&test_records(&db), RELEASE_ID).await;

    let deleted = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("deleting the album's one release reruns the album detail query")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.detail.is_none());
}
