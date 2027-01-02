//! The saves of the releases that wait for a transfer: the downloads that
//! coven makes, and the queue that exports them.

use crate::library::{audio_file, credited_release, GrownLibrary};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::test_fixtures::bulk_library;
use bae_store::Store;
use bae_transfers::output_queue::{
    tables::{self, worker_moves},
    Outputs,
};
use bae_transfers::{OutputEntry, OutputKind, OutputRequest};

/// Run the saves on `library`, some of whose releases each queue has.
pub(crate) async fn save(library: &GrownLibrary) {
    let store = &library.store;
    downloads(store).await;
    let outputs = Outputs::new(store.clone());
    exports(store, &outputs).await;
    // One export waits as the queue is cleared, in the smallest library too,
    // whose other one the person cancels above.
    outputs.enqueue(exported(credited_release(0))).await.unwrap();
    store.call(tables::clear_outputs_on).await.unwrap();
}

/// An export of `release_id`.
pub(crate) fn exported(release_id: String) -> OutputEntry {
    OutputEntry {
        release_id,
        created_at: 0,
        request: OutputRequest { target_dir: "/exports".into(), kind: OutputKind::Export },
    }
}

/// The downloads of coven's as the person changes them: one more asked for,
/// tried again, paused, resumed and cancelled.
async fn downloads(store: &Store) {
    let (release, file) = (credited_release(3), audio_file(store).await);
    store
        .call(move |sql| {
            bae_transfers::queue_pins_of_file_on(sql, std::slice::from_ref(&release), file)?;
            sql.retry_download(&release)?;
            sql.retry_failed_downloads()?;
            sql.set_downloads_paused(false)?;
            sql.set_downloads_paused(true)?;
            sql.cancel_download(&release)?;
            Ok(())
        })
        .await
        .unwrap();
}

/// The entries of `queue` changed as its worker and the person change them:
/// two more queued, run, failed, finished, paused and cancelled.
async fn exports(store: &Store, queue: &Outputs) {
    let [first, second] = [credited_release(1), credited_release(2)];
    queue.enqueue(exported(first.clone())).await.unwrap();
    queue.enqueue(exported(second.clone())).await.unwrap();
    activate(store, &first).await;
    queue.set_paused(true).await.unwrap();
    activate(store, &first).await;
    store
        .call(move |sql| {
            assert!(worker_moves::finish_on(sql, &first)?);
            Ok(())
        })
        .await
        .unwrap();
    fail(store, &second).await;
    queue.cancel(&second).await.unwrap();
    queue.cancel(&bulk_library::release_id(0)).await.unwrap();
}

/// Start the entry of `release`, as the queue's worker does.
async fn activate(store: &Store, release: &str) {
    let release = release.to_string();
    let started = store.call(move |sql| worker_moves::activate_on(sql, &release)).await;
    assert!(started.unwrap());
}

/// Start the entry of `release` and fail it, as the queue's worker does.
async fn fail(store: &Store, release: &str) {
    activate(store, release).await;
    let failure = UiError::diagnostic(UiErrorCategory::Internal, "the export failed");
    let release = release.to_string();
    let failed = store.call(move |sql| worker_moves::fail_on(sql, &release, &failure)).await;
    assert!(failed.unwrap());
}
