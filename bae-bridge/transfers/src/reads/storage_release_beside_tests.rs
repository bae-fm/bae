//! The release an arrow key picks in the Storage Manager list, and where the
//! list shows a release.

use super::tests::{by_title, listed_rows, LIBRARY};
use super::*;

/// A library of six releases, and their ids in the order of the list by title.
async fn six() -> (Store, Vec<String>, bae_util::test_files::TestFolder) {
    let (db, tmp) = LIBRARY.seeded_copy(6).await;
    let read = listed_rows(&db, &by_title(), BridgeStorageFilter::All, "").await;
    let all: Vec<_> = read.rows.iter().map(|(row, _)| row.release.id.clone()).collect();
    assert_eq!(all.len(), 6);
    (db, all, tmp)
}

async fn beside(db: &Store, from: &[&String], top: u64, upward: bool) -> Option<(String, u64)> {
    let from: Vec<String> = from.iter().copied().cloned().collect();
    let all = BridgeStorageFilter::All;
    let title = by_title();
    let found = storage_release_beside(db, &title, all, "", &from, top, upward);
    found.await.unwrap().map(|found| (found.release_id, found.position))
}

fn at(all: &[String], position: usize) -> Option<(String, u64)> {
    Some((all[position].clone(), position as u64))
}

#[tokio::test]
async fn a_key_moves_down_and_up_from_one_release() {
    let (db, all, _tmp) = six().await;
    assert_eq!(beside(&db, &[&all[2]], 0, false).await, at(&all, 3));
    assert_eq!(beside(&db, &[&all[2]], 0, true).await, at(&all, 1));
}

#[tokio::test]
async fn the_release_at_each_end_answers_itself() {
    let (db, all, _tmp) = six().await;
    assert_eq!(beside(&db, &[&all[5]], 0, false).await, at(&all, 5));
    assert_eq!(beside(&db, &[&all[0]], 0, true).await, at(&all, 0));
}

#[tokio::test]
async fn several_releases_start_at_the_end_the_key_goes_past() {
    let (db, all, _tmp) = six().await;
    let from = [&all[3], &all[1], &all[2]];
    assert_eq!(beside(&db, &from, 0, false).await, at(&all, 4));
    assert_eq!(beside(&db, &from, 0, true).await, at(&all, 0));
}

#[tokio::test]
async fn a_release_the_list_does_not_show_starts_at_the_top() {
    let (db, all, _tmp) = six().await;
    let gone = "no-such-release".to_string();
    assert_eq!(beside(&db, &[&gone], 2, false).await, at(&all, 2));
    assert_eq!(beside(&db, &[&gone], 2, true).await, at(&all, 2));
}

#[tokio::test]
async fn no_releases_start_at_the_top() {
    let (db, all, _tmp) = six().await;
    assert_eq!(beside(&db, &[], 4, false).await, at(&all, 4));
    assert_eq!(beside(&db, &[], 4, true).await, at(&all, 4));
}

#[tokio::test]
async fn a_top_past_the_end_answers_no_release() {
    let (db, _, _tmp) = six().await;
    assert_eq!(beside(&db, &[], 6, false).await, None);
    assert_eq!(beside(&db, &[], 6, true).await, None);
}

#[tokio::test]
async fn an_arrow_keys_read_is_one_statement() {
    let (db, all, _tmp) = six().await;
    let log = db.record_statements_for_test().await.unwrap();
    beside(&db, &[&all[2]], 0, false).await.expect("the list has releases");
    assert_eq!(log.take().len(), 1);
}

/// The release, the range and the release left behind that a Shift press of an arrow key reads
/// from `from`, with `anchor` the release picked last without Shift.
async fn extended(
    db: &Store,
    from: &str,
    anchor: &str,
    top: u64,
    upward: bool,
) -> (String, Vec<String>, Option<String>) {
    let from = [from.to_string()];
    let all = BridgeStorageFilter::All;
    let title = by_title();
    let found = storage_extend_beside(db, &title, all, "", &from, Some(anchor), top, upward).await;
    let found = found.unwrap().expect("the list has releases");
    (found.release.release_id, found.range, found.left)
}

#[tokio::test]
async fn a_range_grows_from_the_anchor_to_the_release_picked() {
    let (db, all, _tmp) = six().await;
    let found = extended(&db, &all[2], &all[1], 0, false).await;
    assert_eq!(found, (all[3].clone(), all[1..=3].to_vec(), None));
}

#[tokio::test]
async fn a_press_back_toward_the_anchor_leaves_the_release_picked_last() {
    let (db, all, _tmp) = six().await;
    let found = extended(&db, &all[4], &all[1], 0, true).await;
    assert_eq!(found, (all[3].clone(), all[1..=3].to_vec(), Some(all[4].clone())));
}

#[tokio::test]
async fn an_anchor_the_list_does_not_show_leaves_no_release() {
    let (db, all, _tmp) = six().await;
    let found = extended(&db, &all[2], "no-such-release", 0, false).await;
    assert_eq!(found, (all[3].clone(), vec![all[3].clone()], None));
}

#[tokio::test]
async fn a_release_picked_last_that_the_list_does_not_show_is_not_left_behind() {
    let (db, all, _tmp) = six().await;
    let found = extended(&db, "no-such-release", &all[1], 3, false).await;
    assert_eq!(found, (all[3].clone(), all[1..=3].to_vec(), None));
}

#[tokio::test]
async fn a_shift_keys_read_is_one_statement() {
    let (db, all, _tmp) = six().await;
    let log = db.record_statements_for_test().await.unwrap();
    extended(&db, &all[2], &all[1], 0, false).await;
    assert_eq!(log.take().len(), 1);
}

async fn position(db: &Store, filter: BridgeStorageFilter, release: &str) -> Option<u64> {
    storage_release_position(db, &by_title(), filter, "", release).await.unwrap()
}

#[tokio::test]
async fn a_release_is_where_the_list_shows_it() {
    let (db, all, _tmp) = six().await;
    assert_eq!(position(&db, BridgeStorageFilter::All, &all[3]).await, Some(3));
}

#[tokio::test]
async fn a_release_the_filter_leaves_out_has_no_position() {
    let (db, all, _tmp) = six().await;
    // Each release of the library is local.
    assert_eq!(position(&db, BridgeStorageFilter::Remote, &all[3]).await, None);
}

#[tokio::test]
async fn a_releases_position_read_is_one_statement() {
    let (db, all, _tmp) = six().await;
    let log = db.record_statements_for_test().await.unwrap();
    position(&db, BridgeStorageFilter::All, &all[3]).await.expect("the list shows the release");
    assert_eq!(log.take().len(), 1);
}
