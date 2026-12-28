//! The library the upload and download batches' tests run on: one whose
//! storage is set up, with two releases staged on this device.

/// Run `test` on a library of `schema` whose storage is set up and whose
/// uploads are paused, with the storage it is set up on and a folder for the
/// originals its files are staged from. The store is closed before its runtime
/// ends, as a store still syncing must be.
pub fn run_on_library_with_storage(
    schema: &'static bae_store::Schema,
    test: impl AsyncFnOnce(&bae_store::Store, &coven::MemoryStorage, &bae_util::test_files::TestFolder)
        + Send
        + 'static,
) {
    let clock: coven::ClockRef = std::sync::Arc::new(coven::SystemClock);
    run_on_library_with_storage_on(clock, schema, test);
}

/// [`run_on_library_with_storage`] on `clock`, such as a stopped one, so that
/// a file's retry never comes.
pub fn run_on_library_with_storage_on(
    clock: coven::ClockRef,
    schema: &'static bae_store::Schema,
    test: impl AsyncFnOnce(&bae_store::Store, &coven::MemoryStorage, &bae_util::test_files::TestFolder)
        + Send
        + 'static,
) {
    bae_store::test_devices::on_device_runtime(async move || {
        let dir = bae_util::test_files::TestFolder::new();
        let sources = bae_store::TestSources::on(&clock);
        let storage = std::sync::Arc::new(
            coven::MemoryStorage::builder().clock(sources.clock().clone()).build().unwrap(),
        );
        let (_installation, handle) = bae_store::test_devices::create_first_store(
            schema,
            dir.path(),
            &sources,
            storage.clone(),
        )
        .await;
        let store = sources.store(handle);
        store.set_uploads_paused(true).await.unwrap();
        let originals = bae_util::test_files::TestFolder::new();
        test(&store, &storage, &originals).await;
        store.close().await.expect("close the store");
    });
}

pub const FILE_EARLY: &str = "5b0c3f0e-2d7a-4c61-9a4e-1f2b3c4d5e61";
pub const FILE_LATE: &str = "6c1d4a1f-3e8b-4d72-8b5f-2a3c4d5e6f72";

/// The two releases of `storage_listing`, each with one file staged on this
/// device only.
pub async fn write_releases_with_files(
    store: &bae_store::Store,
    originals: &bae_util::test_files::TestFolder,
) {
    use bae_records::test_fixtures::storage_listing::*;
    write_library(&bae_records::test_fixtures::test_records(store)).await;
    insert_file(store, originals, (FILE_EARLY, RELEASE_EARLY, "early.flac", 3)).await;
    insert_file(store, originals, (FILE_LATE, RELEASE_LATE, "late.flac", 5)).await;
}

/// Move `release` to the cloud, queueing its files to upload.
pub async fn queue_upload(store: &bae_store::Store, release: &str) {
    let moved =
        bae_transfers::storage_moves::move_release_to_cloud(store, release.into()).await.unwrap();
    assert_eq!(moved, 1);
}
