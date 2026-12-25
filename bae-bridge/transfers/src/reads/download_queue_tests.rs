//! The downloads list's reads: what a window, the length, a position and a
//! jump return, which writes rerun them, and how SQLite plans them.

use super::*;
use crate::types::{BridgeDownloadState, BridgeQueueWait};
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::query_plan::query_plan;
use bae_store::test_fixtures::*;
use bae_transfers::tables::worker_moves;
use bae_transfers::{DownloadRequest, Downloads, ReleaseQueueEntry};

/// The key of the entry at `position`.
async fn key_at(db: &Store, position: u64) -> Option<OrderKey> {
    download_key_at(db, position).await.unwrap()
}

/// The ids of `count` releases, which [`hold`] puts in the library.
fn release_ids(count: usize) -> Vec<String> {
    (0..count).map(|i| bae_util::test_ids::test_uuid(&format!("window-release-{i}"))).collect()
}

/// Put `releases` in the library, which has none of them yet.
async fn hold(db: &Store, releases: &[String]) {
    releases
        .iter()
        .fold(person_album_release(), |library, release| library.release(ALBUM_A, release))
        .write(&test_records(db))
        .await;
}

/// `count` releases, put in the library and queued to pin in order.
async fn queue_pins(db: &Store, count: usize) -> Vec<String> {
    let releases = release_ids(count);
    hold(db, &releases).await;
    queue(db, &releases).await;
    releases
}

async fn queue(db: &Store, releases: &[String]) {
    let entries: Vec<_> = releases
        .iter()
        .map(|release_id| ReleaseQueueEntry {
            release_id: release_id.clone(),
            created_at: 7,
            payload: DownloadRequest::Pin,
        })
        .collect();
    Downloads::new(db.clone()).enqueue_all(entries).await.unwrap();
}

/// A window holds its limit of entries from its key on, in the order the
/// person queued them, each with its key; a separate query counts the list's
/// entries, `key_at` returns the key of the entry at a position, or of the
/// last one past the end, and a window from a key starts at the number of
/// entries before the key.
#[tokio::test]
async fn a_window_reads_its_entries_and_the_list_length_its_own() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let releases = queue_pins(&db, 5).await;
    let second = key_at(&db, 1).await.expect("a row at 1");
    let fourth = key_at(&db, 3).await.expect("a row at 3");
    let mut live =
        subscribe_download_window(&db, ListWindow { from: Some(second.clone()), limit: 2 });
    let read = live.next_inline().await.expect("the query stays open").result.unwrap();
    let shown: Vec<String> = read.rows.iter().map(|(row, _key)| row.release_id.clone()).collect();
    assert_eq!(shown, releases[1..3].to_vec());
    assert_eq!(read.rows[0].1, second);
    assert_ne!(read.rows[1].1, fourth, "the window ends before the fourth entry");
    let count = subscribe_download_row_count(&db).next_inline().await.expect("open").unwrap();
    assert_eq!(count, 5);
    assert_eq!(read.before.row, 1);
    assert_eq!(key_at(&db, 99).await, key_at(&db, 4).await);
}

/// A list with no entries has no key at any position.
#[tokio::test]
async fn an_empty_list_has_no_key() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    assert_eq!(key_at(&db, 0).await, None);
    assert_eq!(key_at(&db, 3).await, None);
}

/// An entry queued after a window's last row reruns the length and a window
/// that reads to the list's end, and not a window its limit cut short. An
/// entry past a full window that starts downloading reruns neither that
/// window nor the length.
#[tokio::test]
async fn a_write_after_a_full_window_does_not_rerun_it() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let releases = release_ids(5);
    hold(&db, &releases).await;
    let (releases, later) = releases.split_at(4);
    queue(&db, releases).await;
    let second = key_at(&db, 1).await.expect("a row at 1");
    let mut windows = [ListWindow::top(2), ListWindow { from: Some(second), limit: 50 }]
        .map(|window| subscribe_download_window(&db, window));
    let mut length = subscribe_download_row_count(&db);
    for window in &mut windows {
        window.next_inline().await.expect("the query stays open").result.unwrap();
    }
    length.next_inline().await.expect("open").unwrap();

    queue(&db, later).await;
    assert!(!windows[0].is_marked_for_rerun());
    assert!(windows[1].is_marked_for_rerun());
    assert!(length.is_marked_for_rerun());
    windows[1].next_inline().await.expect("the query stays open").result.unwrap();
    length.next_inline().await.expect("open").unwrap();

    let started = releases[3].clone();
    db.call(move |sql| worker_moves::activate_on::<DownloadRequest>(sql, &started)).await.unwrap();
    assert!(!windows[0].is_marked_for_rerun());
    assert!(windows[1].is_marked_for_rerun());
    assert!(!length.is_marked_for_rerun());
}

/// The controls' read says whether the person paused the queue, beside the
/// phases of its entries.
#[tokio::test]
async fn the_counts_follow_the_pause() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let releases = queue_pins(&db, 2).await;
    let started = releases[0].clone();
    db.call(move |sql| worker_moves::activate_on::<DownloadRequest>(sql, &started)).await.unwrap();
    let mut counts = subscribe_download_counts(&db);
    let running = counts.next_inline().await.expect("open").unwrap();
    assert_eq!((running.total.queued, running.total.active), (1, 1));
    assert_eq!(running.wait, None);
    assert!(!running.paused);

    Downloads::new(db.clone()).set_paused(true).await.unwrap();
    let paused = counts.next_inline().await.expect("open").unwrap();
    assert_eq!((paused.total.queued, paused.total.active), (2, 0));
    assert_eq!(paused.wait, Some(BridgeQueueWait::Paused));
    assert!(paused.paused);
}

/// The controls' read says whether the queue holds any entry and whether any
/// failed, so a screen needs no sum of the phases.
#[tokio::test]
async fn the_counts_say_whether_any_entry_or_failure_is_held() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let releases = release_ids(2);
    hold(&db, &releases).await;
    let mut counts = subscribe_download_counts(&db);
    let mut held = async || {
        let counts = counts.next_inline().await.expect("open").unwrap();
        (counts.has_entries, counts.has_failures)
    };
    assert_eq!(held().await, (false, false));

    queue(&db, &releases).await;
    assert_eq!(held().await, (true, false));

    let failed = releases[0].clone();
    db.call(move |sql| worker_moves::fail_on::<DownloadRequest>(sql, &failed, "offline"))
        .await
        .unwrap();
    assert_eq!(held().await, (true, true));

    let downloads = Downloads::new(db.clone());
    for release in &releases {
        downloads.cancel(release).await.unwrap();
    }
    assert_eq!(held().await, (false, false));
}

/// The window from a key and the count of the entries before it search the
/// queue's own key, the window from the top reads the queue in its key's order, each window joins
/// each entry to its release and its album by key, and neither they nor the
/// jump sort anything or build a table first.
#[tokio::test]
async fn the_list_reads_are_planned_on_the_queue_order() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let window = query_plan(&db, DownloadWindowParams { from: 3, limit: 3 }).await.join("\n");
    assert!(window.contains("USING INTEGER PRIMARY KEY (rowid>?)"), "{window}");
    assert!(window.contains("USING INDEX sqlite_autoindex_releases_1 (id=?)"), "{window}");
    assert!(window.contains("USING INDEX sqlite_autoindex_albums_1 (id=?)"), "{window}");
    let top = query_plan(&db, DownloadTopParams { limit: 3 }).await.join("\n");
    assert!(top.starts_with("SCAN kept"), "{top}");
    assert!(top.contains("USING INDEX sqlite_autoindex_releases_1 (id=?)"), "{top}");
    let before = query_plan(&db, DownloadsBeforeParams { position: 3 }).await.join("\n");
    assert!(before.contains("USING INTEGER PRIMARY KEY (rowid<?)"), "{before}");
    let jump = query_plan(&db, DownloadPlaceAtParams { index: 3 }).await.join("\n");
    for steps in [window, top, before, jump] {
        assert!(!steps.contains("TEMP B-TREE"), "{steps}");
        assert!(!steps.contains("MATERIALIZE"), "{steps}");
    }
}

/// A window reads the rows at or after its key whatever phase they are in.
#[tokio::test]
async fn a_window_shows_each_entry_in_its_phase() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let releases = queue_pins(&db, 2).await;
    let failed = releases[1].clone();
    db.call(move |sql| worker_moves::fail_on::<DownloadRequest>(sql, &failed, "refused"))
        .await
        .unwrap();
    let read = subscribe_download_window(&db, ListWindow::top(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let phases: Vec<_> = read.rows.into_iter().map(|(row, _key)| row.state).collect();
    assert_eq!(
        phases,
        vec![BridgeDownloadState::Queued, BridgeDownloadState::Failed { error: "refused".into() }]
    );
}

/// What one window of the list costs to read, at the top, the middle and the
/// end of a queue of 20,000, 50,000 and 100,000 entries. A measurement, not a
/// check.
mod window_cost {
    use super::*;
    use bae_records::test_fixtures::bulk_library;
    use bae_store::test_fixtures::kept_store::KeptSeeds;
    use bae_store::test_fixtures::window_cost::*;
    use std::future::Future;
    use std::path::Path;
    use std::pin::Pin;

    /// Bumped when `seed` writes different rows, so the kept seeds are made
    /// again.
    const SEED_VERSION: u32 = 1;

    /// Releases `start..end` of the records' [`bulk_library`], a download
    /// queued for each.
    fn seed<'a>(
        store: &'a Store,
        _originals: &'a Path,
        start: u64,
        end: u64,
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(async move {
            store
                .write(move |sql| {
                    bulk_library::insert_on(&sql, start, end)?;
                    let releases: Vec<String> =
                        (start..end).map(bulk_library::release_id).collect();
                    bae_transfers::tables::bulk::queue_downloads_on(&sql, start, &releases)?;
                    Ok::<(), bae_records::IdentityWriteError>(())
                })
                .await
                .unwrap();
        })
    }

    static SEEDS: KeptSeeds = KeptSeeds {
        schema: bae_app_base::SCHEMA,
        version: SEED_VERSION,
        sizes: &SIZES,
        seed,
        seed_name: concat!(module_path!(), "::seed"),
    };

    #[tokio::test]
    #[ignore = "measurement: run optimized, on this Mac, with --ignored --nocapture"]
    async fn window_cost() {
        for n in SIZES {
            let (db, _tmp) = SEEDS.seeded_copy(n).await;
            measure_reads(
                &db,
                "downloads",
                "queued",
                n,
                download_key_at_on,
                |sql, window| {
                    let rows = sql.reads(&download_window_read(window)?)?;
                    Ok(download_window_of(window, rows)?.rows.len())
                },
                |sql, key| {
                    let counted = sql.reads(&downloads_before_read(key)?)?;
                    bae_store::exactly_one::<coven::ReadAs<u64>, _>(counted)
                },
            )
            .await;
        }
    }
}
