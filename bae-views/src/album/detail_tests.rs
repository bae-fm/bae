//! These tests check that the album page's head is a read of one statement and
//! returns no album after the test deletes the album.

use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_util::test_channels::HANG_GUARD;

/// An album's page reads its head in one statement, whatever the number of its
/// releases.
#[tokio::test]
async fn the_head_is_one_statement() {
    let (db, _temp) =
        bae_records::test_fixtures::aggregate_ordering::aggregate_db(crate::TEST_SCHEMA).await;
    let views = crate::LibraryViews::new(db.clone());
    let log = db.record_statements_for_test().await.unwrap();

    let head = views.find_album_head(ALBUM_A).await.unwrap().expect("the album has releases");
    assert_eq!(log.take().len(), 1);
    assert_eq!(head.album.primary_release_id, RELEASE_Z);
}

#[tokio::test]
async fn the_head_delivers_absence_after_deletion() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let views = crate::LibraryViews::new(db.clone());
    let mut head = views.subscribe_album_head(Some(ALBUM_ID.to_string()));
    assert!(head.next_inline().await.expect("the query stays open").result.unwrap().is_some());

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, head.next_inline())
        .await
        .expect("deleting the album's one release reruns the head")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}
