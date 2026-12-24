//! The release an arrow key picks in the Storage Manager list.

use super::tests::{by_title, listed_rows};
use super::*;
use bae_records::test_fixtures::bulk_library;
use bae_store::test_fixtures::temp_db;

/// A library of six releases, and their ids in the order of the list by title.
async fn six() -> (Store, Vec<String>, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    db.write(|sql| {
        bulk_library::insert_on(&sql, 0, 6)?;
        Ok::<(), bae_records::IdentityWriteError>(())
    })
    .await
    .unwrap();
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
