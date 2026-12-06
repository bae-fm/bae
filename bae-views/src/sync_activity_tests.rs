use super::*;

/// How coven's sync state names a cause: the state it shows.
type Names = fn(coven::SyncCause) -> coven::SyncState;
use bae_sync_status::SyncStatusSnapshot;

fn batch(done: u32, total: u32) -> TransferBatch {
    TransferBatch { done, total }
}

/// An upload queue the person paused.
const PAUSED: bae_records::UploadQueueWait =
    bae_records::UploadQueueWait::Paused { by: bae_records::PausedBy::Person };

fn status() -> SyncStatusSnapshot {
    SyncStatusSnapshot {
        coven: coven::SyncStatus { state: coven::SyncState::Synced, last_synced: None },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        error: None,
        location: None,
    }
}

/// The text coven keeps for an S3 failure the provider answered.
const ANSWERED_S3: &str = "S3 answered HTTP 503";

/// A storage failure the provider answered with `ANSWERED_S3`.
fn answered(failure: coven::StorageFailure) -> coven::PendingReason {
    coven::PendingReason::Storage { provider: coven::CloudProvider::S3, failure, answered: true }
}

/// coven's sync state named by the last pass `pass`, as `state` names it.
fn named(pass: coven::LastPass, state: Names) -> coven::SyncState {
    state(coven::SyncCause::Pass(pass))
}

/// Every state a failure names shows as sync's failure, whatever named it:
/// a pass that failed or went offline, a blocked slot with or without the
/// error that blocked it, coven's own failed operation, a pending record, or
/// another copy of this device.
#[test]
fn every_failed_state_shows_its_failure() {
    let slot = coven::Slot::new(3).unwrap();
    let operation = coven::PendingRecord::new(
        coven::PendingSubject::Operation {
            id: coven::OperationId(5),
            kind: coven::OperationKind::Invite,
        },
        answered(coven::StorageFailure::Protocol),
    );
    let states = [
        named(
            coven::LastPass::Failed {
                failure: coven::StatusFailure::Storage(coven::StorageFailure::Protocol),
                error: ANSWERED_S3.into(),
            },
            coven::SyncState::Failed,
        ),
        named(
            coven::LastPass::Offline {
                failure: coven::StorageFailure::Network,
                error: "unreachable".into(),
            },
            coven::SyncState::Offline,
        ),
        named(
            coven::LastPass::Blocked {
                slot,
                reason: answered(coven::StorageFailure::Protocol),
                error: Some(ANSWERED_S3.into()),
            },
            coven::SyncState::Failed,
        ),
        named(
            coven::LastPass::Blocked {
                slot,
                reason: answered(coven::StorageFailure::Protocol),
                error: None,
            },
            coven::SyncState::Failed,
        ),
        named(
            coven::LastPass::Failed {
                failure: coven::StatusFailure::Operation(operation),
                error: "the invite failed".into(),
            },
            coven::SyncState::Failed,
        ),
        coven::SyncState::NoAccess(coven::SyncCause::Pending(coven::PendingRecord::new(
            coven::PendingSubject::Connection,
            answered(coven::StorageFailure::PermissionDenied),
        ))),
        coven::SyncState::NeedsReset {
            reason: coven::ResetReason::Replaced,
            unsent: coven::UnsentWork { writes: 0, files: 0 },
        },
    ];
    for state in states {
        let mut failed = status();
        failed.coven.state = state;
        assert!(failed.failure().is_some(), "{:?}", failed.coven.state);
    }
}

/// A pending record that names the state shows the error coven keeps beside
/// it, in the category of its reason.
#[test]
fn a_pending_records_failure_shows_its_error() {
    let mut record = coven::PendingRecord::new(
        coven::PendingSubject::Connection,
        answered(coven::StorageFailure::Authentication),
    );
    record.cause = Some(ANSWERED_S3.into());
    let mut failed = status();
    failed.coven.state = coven::SyncState::NoAccess(coven::SyncCause::Pending(record));
    assert_eq!(
        failed.failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::storage_category(coven::StorageFailure::Authentication),
            ANSWERED_S3,
        ))
    );
}

/// The first value of a live read.
async fn first<T: Clone + PartialEq + Send + 'static>(
    mut read: bae_store::live_results::LiveResults<coven::LiveQuery<T, bae_store::DbError>>,
) -> T {
    read.next().await.expect("the query stays open").unwrap()
}

/// The activity indicator as one read of `store` finds it.
async fn indicator_now(store: &bae_store::Store) -> SyncIndicator {
    first(crate::LibraryViews::new(store.clone()).subscribe_sync_indicator()).await
}

/// The Uploading line as one read of `store` finds it.
async fn uploads_now(store: &bae_store::Store) -> Option<UploadQueueActivity> {
    first(crate::LibraryViews::new(store.clone()).subscribe_uploading_line()).await
}

/// The Pinning line as one read of `store` finds it.
async fn pins_now(store: &bae_store::Store) -> Option<DownloadQueueActivity> {
    first(crate::LibraryViews::new(store.clone()).subscribe_pinning_line()).await
}

/// The Moving to this device line as one read of `store` finds it.
async fn moves_now(store: &bae_store::Store) -> Option<DownloadQueueActivity> {
    first(crate::LibraryViews::new(store.clone()).subscribe_moving_to_this_device_line()).await
}

/// Run `test` on a library whose storage is set up and whose uploads are
/// paused, with a folder for the originals its files are staged from. The
/// store is closed before its runtime ends, as a store still syncing must be.
pub(crate) fn run_on_library_with_storage(
    test: impl AsyncFnOnce(&bae_store::Store, &bae_util::test_files::TestFolder) + Send + 'static,
) {
    bae_store::test_devices::on_device_runtime(async move || {
        let dir = bae_util::test_files::TestFolder::new();
        let sources = bae_store::TestSources::system();
        let storage = std::sync::Arc::new(
            coven::MemoryStorage::builder().clock(sources.clock().clone()).build().unwrap(),
        );
        let installation = coven::Coven::in_memory(dir.path().to_path_buf());
        let handle = bae_store::test_devices::create_first_store(
            crate::TEST_SCHEMA,
            &installation,
            &sources,
            storage,
        )
        .await;
        let store = sources.store(handle);
        store.set_uploads_paused(true).await.unwrap();
        let originals = bae_util::test_files::TestFolder::new();
        test(&store, &originals).await;
        store.close().await.expect("close the store");
    });
}

pub(crate) const FILE_EARLY: &str = "5b0c3f0e-2d7a-4c61-9a4e-1f2b3c4d5e61";
pub(crate) const FILE_LATE: &str = "6c1d4a1f-3e8b-4d72-8b5f-2a3c4d5e6f72";

/// The two releases of `storage_listing`, each with one file staged on this
/// device only.
pub(crate) async fn write_releases_with_files(
    store: &bae_store::Store,
    originals: &bae_util::test_files::TestFolder,
) {
    use bae_records::test_fixtures::storage_listing::*;
    write_library(&bae_records::test_fixtures::test_records(store)).await;
    insert_file(store, originals, (FILE_EARLY, RELEASE_EARLY, "early.flac", 3)).await;
    insert_file(store, originals, (FILE_LATE, RELEASE_LATE, "late.flac", 5)).await;
}

/// Move `release` to the cloud, queueing its files to upload.
pub(crate) async fn queue_upload(store: &bae_store::Store, release: &str) {
    let moved =
        bae_transfers::storage_moves::move_release_to_cloud(store, release.into()).await.unwrap();
    assert_eq!(moved, 1);
}

/// The upload batch takes in each release as its first file is queued and
/// keeps every one until none has a file queued: a release whose upload was
/// cancelled, or that left the library, stays in the count while another
/// still has files queued, never counting done, and the batch empties once
/// the last release with files queued has none, cancelled or removed.
#[test]
fn the_upload_batch_holds_every_release_queued_until_none_is() {
    use bae_records::test_fixtures::storage_listing::{RELEASE_EARLY, RELEASE_LATE};
    run_on_library_with_storage(async |store, originals| {
        let records = bae_records::test_fixtures::test_records(store);
        write_releases_with_files(store, originals).await;
        assert_eq!(uploads_now(store).await, None, "nothing is queued to upload");

        let batch_now = async || uploads_now(store).await.map(|uploads| uploads.batch);
        queue_upload(store, RELEASE_EARLY).await;
        queue_upload(store, RELEASE_LATE).await;
        assert_eq!(batch_now().await, Some(batch(0, 2)));

        records.cancel_release_uploads(vec![RELEASE_EARLY.into()]).await.unwrap();
        assert_eq!(
            batch_now().await,
            Some(batch(0, 2)),
            "the cancelled release stays in the count while another has files queued"
        );
        records.cancel_release_uploads(vec![RELEASE_LATE.into()]).await.unwrap();
        assert_eq!(batch_now().await, None, "no release has files queued");

        queue_upload(store, RELEASE_EARLY).await;
        assert_eq!(batch_now().await, Some(batch(0, 1)), "a new batch starts from zero");
        queue_upload(store, RELEASE_LATE).await;
        bae_records::test_fixtures::delete_release(&records, RELEASE_EARLY).await;
        assert_eq!(
            batch_now().await,
            Some(batch(0, 2)),
            "the removed release stays in the count while another has files queued"
        );
        bae_records::test_fixtures::delete_release(&records, RELEASE_LATE).await;
        assert_eq!(batch_now().await, None, "the last release with files queued was removed");
    });
}

/// The Uploading line counts releases, a release done once its files are
/// stored: of two releases queued, the one whose file uploaded is done
/// while the other's waits for its missing original. A picture queued
/// alone belongs to no release and shows no line.
#[test]
fn uploading_counts_releases_and_no_cover() {
    use bae_records::test_fixtures::storage_listing::{RELEASE_EARLY, RELEASE_LATE};
    run_on_library_with_storage(async |store, originals| {
        let records = bae_records::test_fixtures::test_records(store);
        write_releases_with_files(store, originals).await;
        queue_upload(store, RELEASE_EARLY).await;
        queue_upload(store, RELEASE_LATE).await;
        originals.remove(FILE_LATE);

        store.set_uploads_paused(false).await.unwrap();
        store.retry_uploads_now().await.unwrap();
        store.set_uploads_paused(true).await.unwrap();
        assert_eq!(uploads_now(store).await.map(|uploads| uploads.batch), Some(batch(1, 2)));

        records.cancel_release_uploads(vec![RELEASE_LATE.into()]).await.unwrap();
        assert_eq!(uploads_now(store).await, None);

        // Sync stopped, the picture's upload stays in the queue.
        bae_store::test_devices::stop_sync(store).await;
        bae_records::test_fixtures::library::RecordsFixture::new()
            .artist(bae_records::test_fixtures::PERSON_A, "Artist Name A")
            .write(&records)
            .await;
        write_image(&records, bae_records::test_fixtures::PERSON_A).await;
        let queued = store.queued_upload_count_for_test().await.unwrap();
        assert_eq!(queued, 1, "the picture waits in the queue");
        assert_eq!(uploads_now(store).await, None);
    });
}

/// An artist image, which stages one file for the cloud.
async fn write_image(records: &bae_records::Records, artist: &str) {
    let image = bae_records::DbPersonImage::stored_jpeg(artist);
    records.write_person_image(&image, artist.as_bytes()).await.unwrap();
}

/// A library with nothing queued, moving or wrong: the indicator is absent,
/// and no transfer line shows.
#[test]
fn a_settled_library_is_quiet() {
    run_on_library_with_storage(async |store, _originals| {
        let indicator = indicator_now(store).await;
        assert!(!indicator.moving);
        assert!(!indicator.held);
        assert_eq!(uploads_now(store).await, None);
        assert_eq!((pins_now(store).await, moves_now(store).await), (None, None));
    });
}

/// The indicator shows the pause symbol while the Uploading line shows what
/// holds its queue and no bytes move, and the line carries the hold.
#[test]
fn a_held_upload_line_holds_the_indicator() {
    use bae_records::test_fixtures::storage_listing::RELEASE_EARLY;
    run_on_library_with_storage(async |store, originals| {
        write_releases_with_files(store, originals).await;
        queue_upload(store, RELEASE_EARLY).await;
        let indicator = indicator_now(store).await;
        assert!(indicator.held && !indicator.moving, "{indicator:?}");
        assert_eq!(
            uploads_now(store).await,
            Some(UploadQueueActivity { batch: batch(0, 1), wait: Some(PAUSED) })
        );
    });
}

/// A queue holds nothing back with no line to say so: a paused upload queue
/// whose batch holds no release leaves the indicator absent.
#[test]
fn a_hold_without_its_line_is_not_held() {
    run_on_library_with_storage(async |store, _originals| {
        let indicator = indicator_now(store).await;
        assert!(!indicator.held, "uploads are paused and nothing is queued");
        assert_eq!(uploads_now(store).await, None);
    });
}
