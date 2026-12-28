//! The picture batch's triggers, over the pictures of covers.

use super::*;
use crate::test_storage::{run_on_library_with_storage, write_releases_with_files};
use bae_records::test_fixtures::storage_listing::{RELEASE_EARLY, RELEASE_LATE};
use bae_records::test_fixtures::{delete_release, test_cover, test_records, write_cover};
use bae_util::test_channels::HANG_GUARD;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// The bytes of the batch's stored pictures and of them all, as one read of
/// `store` finds them.
async fn batch_now(store: &bae_store::Store) -> (i64, i64) {
    let row = store.read_row(PictureBatchReadParams {}).await.unwrap();
    (row.stored_bytes, row.total_bytes)
}

/// Wait until the batch holds `stored` bytes of pictures stored out of
/// `total`.
async fn batch_becomes(store: &bae_store::Store, stored: i64, total: i64) {
    let query = store
        .subscribe_row(PictureBatchReadParams {})
        .process(|row| Ok((row.stored_bytes, row.total_bytes)));
    let mut batch = store.results(query);
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            if batch.next().await.expect("the query stays open").unwrap() == (stored, total) {
                return;
            }
        }
    })
    .await
    .expect("the batch comes to what the test waits for");
}

/// A cover replaced while its pictures wait leaves the batch with the new
/// ones alone, and a release's audio queued to upload is no picture.
#[test]
fn a_cover_replaced_while_it_waits_leaves_its_replacement_alone() {
    run_on_library_with_storage(crate::TEST_SCHEMA, async |store, _storage, originals| {
        let records = test_records(store);
        write_releases_with_files(store, originals).await;
        bae_store::test_devices::stop_sync(store).await;
        crate::test_storage::queue_upload(store, RELEASE_LATE).await;
        assert_eq!(batch_now(store).await, (0, 0), "a release file is no picture");

        // The browse copy, the large copy and the original, each of the same
        // bytes.
        write_cover(&records, RELEASE_EARLY, "abcd").await;
        assert_eq!(batch_now(store).await, (0, 12));
        write_cover(&records, RELEASE_EARLY, "abcdef").await;
        assert_eq!(batch_now(store).await, (0, 18));
    });
}

/// Storage has a cover's two copies while its original waits for the pause:
/// they count stored. Removing the release takes the original out unstored,
/// which ends the batch, so the next cover's batch starts with nothing stored.
#[test]
fn a_picture_removed_while_it_waits_ends_the_batch_with_the_stored_ones() {
    run_on_library_with_storage(crate::TEST_SCHEMA, async |store, storage, originals| {
        let records = test_records(store);
        write_releases_with_files(store, originals).await;
        write_cover(&records, RELEASE_EARLY, "abcd").await;
        batch_becomes(store, 8, 12).await;
        assert_eq!(
            store.queued_upload_count_for_test().await.unwrap(),
            1,
            "the original alone waits"
        );

        delete_release(&records, RELEASE_EARLY).await;
        assert_eq!(batch_now(store).await, (0, 0));

        let creations = Arc::new(Semaphore::new(0));
        storage.gate_creations(creations.clone()).await;
        write_cover(&records, RELEASE_LATE, "abcdef").await;
        assert_eq!(batch_now(store).await, (0, 18));
        creations.add_permits(Semaphore::MAX_PERMITS);
    });
}

/// A cover's original and a file of its release upload as one coven move, as
/// an import into the cloud queues them. The original finishes while the file
/// still uploads: the batch ends then, though the original stays queued with
/// the file, and the next cover's batch starts with nothing stored.
#[test]
fn an_original_stored_while_its_releases_file_uploads_ends_the_batch() {
    run_on_library_with_storage(crate::TEST_SCHEMA, async |store, storage, originals| {
        let records = test_records(store);
        write_releases_with_files(store, originals).await;
        // Larger than one request takes, so it goes in parts, which the test
        // holds.
        let scan = originals.join("scan.jpg");
        originals
            .open_with(&scan, std::fs::OpenOptions::new().write(true).create_new(true))
            .set_len(5 * 1024 * 1024)
            .unwrap();
        let parts = Arc::new(Semaphore::new(0));
        storage.gate_parts(parts.clone()).await;
        records
            .write_cover_with_file_for_test(
                test_cover(RELEASE_EARLY, b"abcd"),
                bae_records::NewReleaseFile::new(
                    RELEASE_EARLY,
                    "scan.jpg",
                    bae_util::content_type::ContentType::Jpeg,
                    bae_records::ReleaseFileRole::Artwork,
                    "7d2e5b20-4f9c-4e83-9c60-3b4d5e6f7083".to_string(),
                    time::UtcDateTime::now(),
                ),
                scan,
            )
            .await
            .unwrap();
        // The copies go out through the pause; the original and the file
        // wait for it.
        batch_becomes(store, 8, 12).await;

        store.set_uploads_paused(false).await.unwrap();
        batch_becomes(store, 0, 0).await;
        assert_eq!(
            store.queued_upload_count_for_test().await.unwrap(),
            2,
            "the original and the file wait for the move"
        );

        store.set_uploads_paused(true).await.unwrap();
        let creations = Arc::new(Semaphore::new(0));
        storage.gate_creations(creations.clone()).await;
        write_cover(&records, RELEASE_LATE, "abcdef").await;
        assert_eq!(batch_now(store).await, (0, 18));
        creations.add_permits(Semaphore::MAX_PERMITS);
        parts.add_permits(Semaphore::MAX_PERMITS);
    });
}

/// A cover's original being sent alone, its copies stored, is a picture being
/// sent: the bar counts it over the batch it finishes.
#[test]
fn an_original_sent_alone_counts_as_a_picture_being_sent() {
    run_on_library_with_storage(crate::TEST_SCHEMA, async |store, storage, originals| {
        let records = test_records(store);
        write_releases_with_files(store, originals).await;
        write_cover(&records, RELEASE_EARLY, "abcd").await;
        batch_becomes(store, 8, 12).await;

        let (started, held) = tokio::sync::oneshot::channel();
        let (resume, resumed) = tokio::sync::oneshot::channel();
        storage
            .hold_next_creation(
                coven::ObjectPrefix::files(store.store_id_for_test()),
                started,
                resumed,
            )
            .await;
        store.set_uploads_paused(false).await.unwrap();
        tokio::time::timeout(HANG_GUARD, held).await.expect("the original is sent").unwrap();
        let bar = store.read(|sql| crate::picture_bar_on(&sql)).await.unwrap();
        assert_eq!(bar.done, 8.0 / 12.0);
        assert_eq!(bar.moving.iter().map(|moving| moving.share).collect::<Vec<_>>(), [4.0 / 12.0]);
        assert!(store.read_row(PictureSendingReadParams {}).await.unwrap().sending);

        resume.send(()).unwrap();
        batch_becomes(store, 0, 0).await;
    });
}
