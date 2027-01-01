//! The saves of the two queues of releases that wait for a transfer: the one
//! that downloads them, and the one that exports them.

use crate::library::{credited_release, GrownLibrary};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::test_fixtures::{bulk_library, test_records};
use bae_store::Store;
use bae_transfers::queued_releases::QueuedReleases;
use bae_transfers::tables::{self, worker_moves, QueuedPayload};
use bae_transfers::{
    DownloadRequest, Downloads, OutputKind, OutputRequest, Outputs, ReleaseQueueEntry,
};

/// Run the saves on `library`, whose queues have each tenth of its releases.
pub(crate) async fn save(library: &GrownLibrary) {
    let store = &library.store;
    let downloads = Downloads::new(store.clone());
    let both = vec![credited_release(0), credited_release(3)];
    downloads.enqueue_pins(both, 0).await.unwrap();
    // The person asks to move a release to this device while it waits to be
    // pinned.
    store
        .call(|sql| {
            let folder = std::path::Path::new("/albums");
            worker_moves::queue_move_to_this_device_on(sql, &credited_release(3), folder, 0)
        })
        .await
        .unwrap();
    moved(store, &downloads, DownloadRequest::Pin).await;
    wait_for_original(store, credited_release(0)).await;
    let exported = OutputRequest { target_dir: "/exports".into(), kind: OutputKind::Export };
    let outputs = Outputs::new(store.clone());
    moved(store, &outputs, exported.clone()).await;
    // One export waits as the queues are cleared, in the smallest library too,
    // whose other one the person cancels above.
    let waits =
        ReleaseQueueEntry { release_id: credited_release(0), created_at: 0, payload: exported };
    outputs.enqueue_all(vec![waits]).await.unwrap();
    store.call(tables::clear_transfers_on).await.unwrap();
    // The saves that follow open the library, whose worker would run what the
    // queue has.
    downloads.set_paused(true).await.unwrap();
}

/// The entries of `queue` changed as its worker and the person change them:
/// two more queued as `payload`, run, failed, tried again, paused and
/// cancelled.
async fn moved<P: QueuedPayload, Progress: Clone + PartialEq + Send + Sync + 'static>(
    store: &Store,
    queue: &QueuedReleases<P, Progress>,
    payload: P,
) {
    let [first, second] = [credited_release(1), credited_release(2)];
    let entry = |release: &String| ReleaseQueueEntry {
        release_id: release.clone(),
        created_at: 0,
        payload: payload.clone(),
    };
    queue.enqueue_all(vec![entry(&first), entry(&second)]).await.unwrap();
    fail::<P>(store, &first, false).await;
    queue.retry_failed_release(&first).await.unwrap();
    fail::<P>(store, &first, true).await;
    queue.retry_failed().await.unwrap();

    activate::<P>(store, &first).await;
    queue.set_paused(true).await.unwrap();
    activate::<P>(store, &first).await;
    store
        .call(move |sql| {
            assert!(worker_moves::finish_on::<P>(sql, &first)?);
            Ok(())
        })
        .await
        .unwrap();
    queue.cancel(&second).await.unwrap();
    queue.cancel(&bulk_library::release_id(0)).await.unwrap();
}

/// The queued pin of `release` starts, and waits for the release's first
/// original, which is missing on the computer that keeps the library.
async fn wait_for_original(store: &Store, release: String) {
    let file = test_records(store).get_files_for_release(&release).await.unwrap()[0].file;
    activate::<DownloadRequest>(store, &release).await;
    let waits = store
        .call(move |sql| {
            worker_moves::wait_for_original_on(sql, &release, file, coven::OriginalProblem::Missing)
        })
        .await;
    assert!(waits.unwrap());
}

/// Start the entry of `release`, as the queue's worker does.
async fn activate<P: QueuedPayload>(store: &Store, release: &str) {
    let release = release.to_string();
    let started = store.call(move |sql| worker_moves::activate_on::<P>(sql, &release)).await;
    assert!(started.unwrap());
}

/// Fail the entry of `release`, before its work starts or once it is `active`.
async fn fail<P: QueuedPayload>(store: &Store, release: &str, active: bool) {
    let failure = UiError::diagnostic(UiErrorCategory::Internal, "the transfer failed");
    if active {
        activate::<P>(store, release).await;
    }
    let release = release.to_string();
    let failed = store
        .call(move |sql| {
            if active {
                worker_moves::fail_active_on::<P>(sql, &release, &failure)
            } else {
                worker_moves::fail_on::<P>(sql, &release, &failure)
            }
        })
        .await;
    assert!(failed.unwrap());
}
