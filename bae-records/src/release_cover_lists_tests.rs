//! How a release's cover list is replaced, capped and deleted.

use super::*;
use crate::test_fixtures::live_query::{live_db, RELEASE_ID};
use crate::Records;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverLabel, CoverStanding, RemoteImageSet};
use bae_store::Store;

fn offered(url: &str) -> RemoteCover {
    RemoteCover {
        image: RemoteImageSet::original(url.to_string()),
        label: CoverLabel::Lead { release_group: false },
        source: Catalog::Discogs,
        standing: CoverStanding::Stated,
    }
}

async fn rows(db: &Store, release: &str) -> (i64, i64) {
    let release = release.to_string();
    let kept = db
        .read(move |sql| bae_store::statement_row(&sql, &ReleaseCoverRowsParams { release }))
        .await
        .unwrap();
    (kept.fetches, kept.entries)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_replaces_the_list_of_the_last() {
    let (db, _temp) = live_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    records
        .replace_release_covers(RELEASE_ID, Some(vec![offered("https://d.example/1"); 3]))
        .await
        .unwrap();
    assert_eq!(rows(&db, RELEASE_ID).await, (1, 3));

    records
        .replace_release_covers(RELEASE_ID, Some(vec![offered("https://d.example/2")]))
        .await
        .unwrap();
    assert_eq!(rows(&db, RELEASE_ID).await, (1, 1));

    records.replace_release_covers(RELEASE_ID, None).await.unwrap();
    assert_eq!(rows(&db, RELEASE_ID).await, (1, 0), "an unlinked release keeps its answer only");
}

#[tokio::test(flavor = "multi_thread")]
async fn deleting_the_release_deletes_what_was_fetched_for_it() {
    let (db, _temp) = live_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    records
        .replace_release_covers(RELEASE_ID, Some(vec![offered("https://d.example/1")]))
        .await
        .unwrap();

    crate::test_fixtures::delete_release(&records, RELEASE_ID).await;

    assert_eq!(rows(&db, RELEASE_ID).await, (0, 0));
}

/// `count` releases of one album, in the order they are fetched and opened.
async fn releases(db: &Store, count: usize) -> Vec<String> {
    let ids: Vec<String> = (0..count)
        .map(|number| bae_util::test_ids::test_uuid(&format!("release {number}")))
        .collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    crate::test_fixtures::album_with_releases(
        &crate::test_fixtures::test_records(db),
        &bae_util::test_ids::test_uuid("many releases"),
        "Many releases",
        &refs,
    )
    .await;
    ids
}

/// The releases of `ids` that keep a fetched list.
async fn releases_keeping_a_list(db: &Store, ids: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    for id in ids {
        if rows(db, id).await.0 == 1 {
            kept.push(id.clone());
        }
    }
    kept
}

async fn fetch_for(records: &Records, release: &str) {
    records
        .replace_release_covers(release, Some(vec![offered("https://d.example/a")]))
        .await
        .unwrap();
}

/// A fetch that stores a list keeps the lists of the 100 releases opened
/// last.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_keeps_the_lists_of_the_hundred_releases_opened_last() {
    let (db, _temp) = live_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let ids = releases(&db, 101).await;
    for id in &ids[..100] {
        fetch_for(&records, id).await;
    }
    assert_eq!(releases_keeping_a_list(&db, &ids).await.len(), 100);

    fetch_for(&records, &ids[100]).await;

    let kept = releases_keeping_a_list(&db, &ids).await;
    assert_eq!(kept.len(), 100);
    assert!(!kept.contains(&ids[0]), "the release opened longest ago lost its list");
    assert!(kept.contains(&ids[100]));
}

/// Opening a release's gallery makes its list the one opened last, so a
/// later fetch deletes another release's list.
#[tokio::test(flavor = "multi_thread")]
async fn opening_a_release_keeps_its_list_over_older_openings() {
    let (db, _temp) = live_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let ids = releases(&db, 101).await;
    for id in &ids[..100] {
        fetch_for(&records, id).await;
    }

    records.mark_release_covers_opened(&ids[0]).await.unwrap();
    fetch_for(&records, &ids[100]).await;

    let kept = releases_keeping_a_list(&db, &ids).await;
    assert!(kept.contains(&ids[0]), "the opened release kept its list");
    assert!(!kept.contains(&ids[1]), "the release opened longest ago lost its list");
}

/// A release with no list has nothing to record when it opens.
#[tokio::test(flavor = "multi_thread")]
async fn opening_a_release_with_no_list_stores_nothing() {
    let (db, _temp) = live_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);

    records.mark_release_covers_opened(RELEASE_ID).await.unwrap();

    assert_eq!(rows(&db, RELEASE_ID).await, (0, 0));
}
