//! The downloads list's reads: what a window, the length, a position and a
//! jump return, which writes rerun them, and how SQLite plans them.

use super::*;
use crate::types::{BridgeDownloadState, BridgeQueueWait, BridgeTransferWait};
use bae_app_base::test_libraries::{
    connect_storage, insert_local_release_with_files, storage_library, TestLibrary,
};
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::query_plan::query_plan;
use bae_store::test_fixtures::*;
use bae_util::test_files::TestFolder;

/// A library in `folder` with its storage set up and its sync stopped, so that
/// coven runs no download and each one stays queued.
async fn library_out_of_sync(folder: &TestFolder) -> TestLibrary {
    let (library, storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    library.store().stop_sync().await.unwrap();
    library
}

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
    queue(db, &releases, stored_file(db).await).await;
    releases
}

/// A file that the library has on this device, for the pins of releases that
/// have none of their own.
async fn stored_file(db: &Store) -> coven::FileId {
    let folder = TestFolder::new();
    let records = test_records(db);
    let files: [(&str, &[u8]); 1] = [("a.flac", b"a")];
    let stored =
        insert_local_release_with_files(&records, &folder, "stored", "Album Title", &files).await;
    records.get_files_for_release(&stored.id).await.unwrap()[0].file
}

/// Ask coven to pin each of `releases`, in order, with `file` in the place of
/// its files.
async fn queue(db: &Store, releases: &[String], file: coven::FileId) {
    let releases = releases.to_vec();
    db.call(move |sql| bae_transfers::queue_pins_of_file_on(sql, &releases, file)).await.unwrap();
}

/// Cancel the download of `release`.
async fn cancel(db: &Store, release: &str) {
    let release = release.to_string();
    db.call(move |sql| Ok(sql.cancel_download(&release)?)).await.unwrap();
}

/// A part of the Pinning screen's summary line.
fn part(key: &str, count: u64) -> BridgeCountLabel {
    BridgeCountLabel { key: key.to_string(), count }
}

/// A window holds its limit of entries from its key on, in the order the
/// person queued them, each with its key; a separate query counts the list's
/// entries, `key_at` returns the key of the entry at a position, or of the
/// last one past the end, and a window from a key starts at the number of
/// entries before the key.
#[tokio::test]
async fn a_window_reads_its_entries_and_the_list_length_its_own() {
    let folder = TestFolder::new();
    let library = library_out_of_sync(&folder).await;
    let db = library.store();
    let releases = queue_pins(db, 5).await;
    let second = key_at(db, 1).await.expect("a row at 1");
    let fourth = key_at(db, 3).await.expect("a row at 3");
    let mut live =
        subscribe_download_window(db, ListWindow { from: Some(second.clone()), limit: 2 });
    let read = live.next_inline().await.expect("the query stays open").result.unwrap();
    let shown: Vec<String> = read.rows.iter().map(|(row, _key)| row.release_id.clone()).collect();
    assert_eq!(shown, releases[1..3].to_vec());
    assert_eq!(read.rows[0].1, second);
    assert_ne!(read.rows[1].1, fourth, "the window ends before the fourth entry");
    let count = subscribe_download_row_count(db).next_inline().await.expect("open").unwrap();
    assert_eq!(count, 5);
    assert_eq!(read.before.row, 1);
    assert_eq!(key_at(db, 99).await, key_at(db, 4).await);
}

/// A list with no entries has no key at any position.
#[tokio::test]
async fn an_empty_list_has_no_key() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    assert_eq!(key_at(&db, 0).await, None);
    assert_eq!(key_at(&db, 3).await, None);
}

/// An entry queued after a window's last row reruns the length and a window
/// that reads to the list's end, and not a window its limit cut short.
#[tokio::test]
async fn a_write_after_a_full_window_does_not_rerun_it() {
    let folder = TestFolder::new();
    let library = library_out_of_sync(&folder).await;
    let db = library.store();
    let releases = release_ids(5);
    hold(db, &releases).await;
    let (releases, later) = releases.split_at(4);
    let file = stored_file(db).await;
    queue(db, releases, file).await;
    let second = key_at(db, 1).await.expect("a row at 1");
    let mut windows = [ListWindow::top(2), ListWindow { from: Some(second), limit: 50 }]
        .map(|window| subscribe_download_window(db, window));
    let mut length = subscribe_download_row_count(db);
    for window in &mut windows {
        window.next_inline().await.expect("the query stays open").result.unwrap();
    }
    length.next_inline().await.expect("open").unwrap();

    queue(db, later, file).await;
    assert!(!windows[0].is_marked_for_rerun());
    assert!(windows[1].is_marked_for_rerun());
    assert!(length.is_marked_for_rerun());
}

/// The controls' read counts the entries, and says whether the person paused
/// the queue apart from what holds it: with no sync running the entries wait
/// either way.
#[tokio::test]
async fn the_counts_follow_the_pause() {
    let folder = TestFolder::new();
    let library = library_out_of_sync(&folder).await;
    let db = library.store();
    queue_pins(db, 2).await;
    let mut counts = subscribe_download_counts(db);
    let held = counts.next_inline().await.expect("open").unwrap();
    assert_eq!(held.pin_summary, [part("core.queue.queued_to_pin", 2)]);
    assert_eq!(held.wait, Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }));
    assert!(!held.paused);

    db.call(|sql| Ok(sql.set_downloads_paused(true)?)).await.unwrap();
    let paused = counts.next_inline().await.expect("open").unwrap();
    assert_eq!(paused.pin_summary, [part("core.queue.queued_to_pin", 2)]);
    assert_eq!(paused.wait, Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }));
    assert!(paused.paused);
}

/// The controls' read says whether the queue holds any entry, so a screen
/// needs no sum of the phases.
#[tokio::test]
async fn the_counts_say_whether_any_entry_is_held() {
    let folder = TestFolder::new();
    let library = library_out_of_sync(&folder).await;
    let db = library.store();
    let mut counts = subscribe_download_counts(db);
    let mut held = async || {
        let counts = counts.next_inline().await.expect("open").unwrap();
        (counts.has_entries, counts.has_failures)
    };
    assert_eq!(held().await, (false, false));

    let releases = queue_pins(db, 1).await;
    assert_eq!(held().await, (true, false));

    cancel(db, &releases[0]).await;
    assert_eq!(held().await, (false, false));
}

/// The window from a key and the count of the entries before it search the
/// index of coven's places, the window from the top reads that index in order,
/// each window joins each entry to its release and its album by key, and
/// neither they nor the jump sort anything or build a table first.
#[tokio::test]
async fn the_list_reads_are_planned_on_the_queue_order() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let window = query_plan(&db, DownloadWindowParams { from: 3, limit: 3 }).await.join("\n");
    assert!(window.contains("INDEX sqlite_autoindex_coven_downloads_2 (position>?)"), "{window}");
    assert!(window.contains("USING INDEX sqlite_autoindex_releases_1 (id=?)"), "{window}");
    assert!(window.contains("USING INDEX sqlite_autoindex_albums_1 (id=?)"), "{window}");
    let top = query_plan(&db, DownloadTopParams { limit: 3 }).await.join("\n");
    assert!(top.contains("SCAN asked USING INDEX sqlite_autoindex_coven_downloads_2"), "{top}");
    assert!(top.contains("USING INDEX sqlite_autoindex_releases_1 (id=?)"), "{top}");
    let before = query_plan(&db, DownloadsBeforeParams { position: 3 }).await.join("\n");
    assert!(before.contains("coven_downloads_2 (position<?)"), "{before}");
    let jump = query_plan(&db, DownloadPlaceAtParams { index: 3 }).await.join("\n");
    for steps in [window, top, before, jump] {
        assert!(!steps.contains("TEMP B-TREE"), "{steps}");
        assert!(!steps.contains("MATERIALIZE"), "{steps}");
    }
}

/// A pin that failed shows in its place with its error, above one that waits,
/// and the counts say that the queue has a failure.
#[tokio::test]
async fn a_failed_pin_keeps_its_place_and_counts_as_failed() {
    let folder = TestFolder::new();
    let (library, storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    let (db, transfers) = (library.store(), library.transfers());
    let mut releases = Vec::new();
    for name in ["failed", "queued"] {
        let files: [(&str, &[u8]); 1] = [("a.flac", b"a")];
        let release = insert_local_release_with_files(
            library.records(),
            &folder,
            name,
            "Album Title",
            &files,
        )
        .await;
        releases.push(release.id);
    }
    // No file of it is in the cloud, so its pin fails.
    bae_app_base::test_libraries::pin_and_wait(transfers, &releases[0]).await.unwrap_err();
    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![releases[1].clone()]).await.unwrap();

    let read = subscribe_download_window(db, ListWindow::top(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let rows: Vec<_> =
        read.rows.into_iter().map(|(row, _key)| (row.release_id, row.state)).collect();
    assert!(
        matches!(
            rows.as_slice(),
            [(first, BridgeDownloadState::Failed { .. }), (second, BridgeDownloadState::Queued)]
                if [first, second] == [&releases[0], &releases[1]]
        ),
        "{rows:?}"
    );
    let counts = subscribe_download_counts(db).next_inline().await.expect("open").unwrap();
    assert!(counts.has_failures);
}
