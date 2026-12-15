//! The upload batch's triggers and counts.

use crate::test_storage::{
    queue_upload, run_on_library_with_storage, write_releases_with_files, FILE_LATE,
};

/// The upload batch's counts, as `(done, total)`, as one read of `store` finds
/// them.
async fn batch_now(store: &bae_store::Store) -> (u32, u32) {
    store.read(|sql| super::upload_batch_on(&sql)).await.unwrap()
}

/// The upload batch takes in each release as its first file is queued and
/// keeps every one until none has a file queued: a release whose upload was
/// cancelled, or that left the library, stays in the count while another
/// still has files queued, never counting done, and the batch empties once
/// the last release with files queued has none, cancelled or removed.
#[test]
fn the_upload_batch_holds_every_release_queued_until_none_is() {
    use bae_records::test_fixtures::storage_listing::{RELEASE_EARLY, RELEASE_LATE};
    run_on_library_with_storage(crate::TEST_SCHEMA, async |store, _storage, originals| {
        let records = bae_records::test_fixtures::test_records(store);
        write_releases_with_files(store, originals).await;
        assert_eq!(batch_now(store).await, (0, 0), "nothing is queued to upload");

        queue_upload(store, RELEASE_EARLY).await;
        queue_upload(store, RELEASE_LATE).await;
        assert_eq!(batch_now(store).await, (0, 2));

        records.cancel_release_uploads(vec![RELEASE_EARLY.into()]).await.unwrap();
        assert_eq!(
            batch_now(store).await,
            (0, 2),
            "the cancelled release stays in the count while another has files queued"
        );
        records.cancel_release_uploads(vec![RELEASE_LATE.into()]).await.unwrap();
        assert_eq!(batch_now(store).await, (0, 0), "no release has files queued");

        queue_upload(store, RELEASE_EARLY).await;
        assert_eq!(batch_now(store).await, (0, 1), "a new batch starts from zero");
        queue_upload(store, RELEASE_LATE).await;
        bae_records::test_fixtures::delete_release(&records, RELEASE_EARLY).await;
        assert_eq!(
            batch_now(store).await,
            (0, 2),
            "the removed release stays in the count while another has files queued"
        );
        bae_records::test_fixtures::delete_release(&records, RELEASE_LATE).await;
        assert_eq!(
            batch_now(store).await,
            (0, 0),
            "the last release with files queued was removed"
        );
    });
}

/// The upload batch counts releases, a release done once its files are
/// stored: of two releases queued, the one whose file uploaded is done
/// while the other's waits for its missing original. A picture queued
/// alone belongs to no release and counts in no batch.
#[test]
fn the_upload_batch_counts_releases_and_no_cover() {
    use bae_records::test_fixtures::storage_listing::{RELEASE_EARLY, RELEASE_LATE};
    run_on_library_with_storage(crate::TEST_SCHEMA, async |store, _storage, originals| {
        let records = bae_records::test_fixtures::test_records(store);
        write_releases_with_files(store, originals).await;
        queue_upload(store, RELEASE_EARLY).await;
        queue_upload(store, RELEASE_LATE).await;
        originals.remove(FILE_LATE);

        store.set_uploads_paused(false).await.unwrap();
        store.retry_uploads_now().await.unwrap();
        store.set_uploads_paused(true).await.unwrap();
        assert_eq!(batch_now(store).await, (1, 2));

        records.cancel_release_uploads(vec![RELEASE_LATE.into()]).await.unwrap();
        assert_eq!(batch_now(store).await, (0, 0));

        // Sync stopped, the picture's upload stays in the queue.
        bae_store::test_devices::stop_sync(store).await;
        bae_records::test_fixtures::library::RecordsFixture::new()
            .artist(bae_records::test_fixtures::PERSON_A, "Artist Name A")
            .write(&records)
            .await;
        write_image(&records, bae_records::test_fixtures::PERSON_A).await;
        let queued = store.queued_upload_count_for_test().await.unwrap();
        assert_eq!(queued, 1, "the picture waits in the queue");
        assert_eq!(batch_now(store).await, (0, 0));
    });
}

/// An artist image, which stages one file for the cloud.
async fn write_image(records: &bae_records::Records, artist: &str) {
    let image = bae_records::DbPersonImage::stored_jpeg(artist);
    records.write_person_image(&image, artist.as_bytes()).await.unwrap();
}
