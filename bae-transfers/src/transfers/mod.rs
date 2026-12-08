//! The owner of the library's transfers: moves of releases to the cloud,
//! pins, unpins and moves to this device, the download queue that runs pins
//! and moves to this device one release at a time, and on desktop the export
//! and save queue and the one-track save. It runs the queues' workers and
//! every file operation it starts until the library closes.

use std::future::Future;
#[cfg(any(test, feature = "test-utils"))]
use std::sync::Arc;

use bae_diagnostics::{Diagnostics, OwnedTasks, TelemetryEvent};
use bae_records::DbFile;
#[cfg(desktop)]
use bae_records::{CoverCopy, DbRelease};
use bae_types::release_storage::ReleaseStorageAction;
#[cfg(desktop)]
use std::path::Path;

use bae_store::Store;
use bae_util::task_failure::Bug;
use coven::ClockRef;
use tokio_util::sync::CancellationToken;

#[cfg(desktop)]
use crate::Outputs;
use crate::{Downloads, RunningOp};

mod downloads;
mod error;
/// Exporting and saving are desktop-only, with the export queue and the save
/// encoder. An output writes a directory tree next to the person's chosen
/// folder (a hidden staging sibling, a marker file, a rename into place),
/// which a sandboxed iOS or Android document URL does not offer. Compiling the
/// producers out with the worker makes a mobile export call a compile error
/// rather than a release that sits `Queued` with nothing to run it.
#[cfg(desktop)]
mod export;
mod locality;
#[cfg(desktop)]
mod output;
#[cfg(desktop)]
mod output_file;
mod pin;
pub mod pin_transfer;
#[cfg(desktop)]
mod save;
#[cfg(desktop)]
mod save_encoder;
mod uploads;

pub use error::{TransferError, TransferWork};
#[cfg(any(test, feature = "test-utils"))]
pub use pin::Held;
#[cfg(desktop)]
pub use save::{ResolvedSaveTags, SaveTags};
pub use uploads::{UploadBatchFailure, UploadReceipt, UploadReleasesOutcome};

/// The library's transfers over its store. Clones share the queues and the
/// tasks.
#[derive(Clone)]
pub struct Transfers {
    store: Store,
    /// The preferences an export or a save records its last preset in.
    #[cfg(desktop)]
    preferences: bae_preferences::PreferencesRow,
    records: bae_records::Records,
    clock: ClockRef,
    /// The installation's budget of open files, which every read of the
    /// person's files an export or a save makes takes its places from.
    #[cfg(desktop)]
    files: coven::FileBudget,
    diagnostics: Diagnostics,
    runtime: tokio::runtime::Handle,
    /// The queues' workers and the file operations, which closing the
    /// transfers ends and waits for.
    tasks: OwnedTasks,
    /// The "Pin for offline" and move-to-this-device queue: its table, which
    /// the Downloads pane and the detail views read, and the bytes its active
    /// download has moved. Kept, with its pause, as the library opens (a
    /// release that wasn't fully pinned stays as it was and its entry runs
    /// again).
    downloads: Downloads,
    /// The "Export…" and save queue: its table, which the inspector reads, and
    /// the percent its active output has reached. Emptied as the library
    /// opens. An output changes no release state: it only reads, and writes
    /// to a folder the person chose.
    #[cfg(desktop)]
    outputs: Outputs,
    /// Where a test holds each run of a pin's query of which of its
    /// release's files are kept.
    #[cfg(any(test, feature = "test-utils"))]
    pin_reads_hold: Arc<pin::Hold>,
}

impl std::fmt::Debug for Transfers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transfers").field("store", &self.store).finish_non_exhaustive()
    }
}

impl Transfers {
    /// Open the transfers over the library's store and start the queues'
    /// workers on `runtime`: coven moves files as this device's preferences
    /// say, the download queue and its pause are kept, and the export queue
    /// opens empty and running. `closing` ends their tasks when it is
    /// cancelled, and [`Self::close`] waits for them.
    pub async fn open(
        store: Store,
        #[cfg(desktop)] preferences: bae_preferences::PreferencesRow,
        records: bae_records::Records,
        clock: ClockRef,
        #[cfg(desktop)] files: coven::FileBudget,
        diagnostics: Diagnostics,
        runtime: tokio::runtime::Handle,
        closing: CancellationToken,
    ) -> Result<Self, bae_store::DbError> {
        // The store opens running one transfer per direction, the least any
        // preference allows, so nothing it starts before this exceeds them.
        store.set_transfer_limits(bae_preferences::preferences(&store).await?.transfer_limits());
        // The download queue and its pause are kept: a release not fully
        // pinned stays as it was and its entry runs again. The library opens
        // with the export queue empty and running, before the workers start.
        store.call(crate::tables::clear_transfers_on).await?;
        let transfers = Self {
            downloads: Downloads::new(store.clone()),
            #[cfg(desktop)]
            outputs: Outputs::new(store.clone()),
            tasks: OwnedTasks::new(diagnostics.clone(), runtime.clone(), closing),
            store,
            #[cfg(desktop)]
            preferences,
            records,
            clock,
            #[cfg(desktop)]
            files,
            diagnostics,
            runtime,
            #[cfg(any(test, feature = "test-utils"))]
            pin_reads_hold: Arc::default(),
        };
        transfers.start_queue_workers().expect("transfers being opened have not closed");
        Ok(transfers)
    }

    fn start_queue_workers(&self) -> Result<(), TransferError> {
        self.spawn_queue_worker("download queue worker", |transfers| async move {
            transfers.run_download_worker().await;
        })?;
        #[cfg(desktop)]
        self.spawn_queue_worker("output queue worker", |transfers| async move {
            transfers.run_output_worker().await;
        })?;
        Ok(())
    }

    fn spawn_queue_worker<F, Fut>(
        &self,
        task_name: &'static str,
        worker: F,
    ) -> Result<(), TransferError>
    where
        F: FnOnce(Self) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        // Each entry's own panic fails that entry and the worker goes on, so
        // what reaches here is a panic in the worker's reads and writes of
        // its table: reported, and the queue then waits until the library
        // opens again, which empties the table.
        Ok(self.tasks.spawn_supervised(task_name, worker(self.clone()), |_| {})?)
    }

    /// End the queues' workers and every file operation, and wait for each
    /// to be gone, with whatever it held. A file operation's own rollback
    /// runs before this returns.
    pub async fn close(&self) {
        self.tasks.close().await;
    }

    /// A file operation owns its rollback even when its caller disappears. A
    /// panic in it is reported as a bug and fails it as something that went
    /// wrong; an operation whose rollback must run on a panic catches it
    /// before the rollback, as a pin does. `operation` starts the work,
    /// handed a token of its own that closing the transfers cancels.
    async fn run_file_operation<T, Fut>(
        &self,
        name: &'static str,
        operation: impl FnOnce(CancellationToken) -> Fut,
    ) -> Result<T, TransferError>
    where
        T: Send + 'static,
        Fut: Future<Output = Result<T, TransferError>> + Send + 'static,
    {
        let task = self.tasks.spawn_tracked(name, operation, move |caught| {
            let result = caught.unwrap_or_else(|bug| Err(bug.into()));
            if let Err(error) = &result {
                tracing::error!(operation = name, %error, "file operation failed");
            }
            result
        })?;
        // The task catches its work's panic and hands it back, so its join
        // fails only as its runtime ends it.
        task.await.map_err(|error| {
            self.diagnostics.bug(bae_util::task_failure::TaskFailed::of_join(name, error))
        })?
    }

    /// Run `task` on the runtime and hand how it ended, its value or its
    /// panic, reported first, to `end` ([`Diagnostics::spawn_ending`]). The
    /// running operation a cancel aborts, whose outcome is what `end`
    /// returned.
    fn spawn_ending<T: Send + 'static, U: Send + 'static>(
        &self,
        name: &'static str,
        task: impl Future<Output = T> + Send + 'static,
        end: impl FnOnce(Result<T, Bug>) -> U + Send + 'static,
    ) -> RunningOp<impl Future<Output = Result<U, bae_diagnostics::Unfinished>> + Send + 'static>
    {
        let task = self.diagnostics.spawn_ending(&self.runtime, name, task, end);
        RunningOp::new(task.abort_handle(), task.outcome())
    }

    fn record_telemetry(&self, event: TelemetryEvent) {
        self.diagnostics.event(event);
    }

    /// A transfer queue's own table failed to read or write in its worker,
    /// which has nobody to tell: the worker waits for the next command.
    fn report_queue_store_failure(&self, queue: &str, error: &bae_store::DbError) {
        self.diagnostics.report_failure(&format!("read or write the {queue} queue's table"), error);
    }

    /// Every entry of the download queue now, for a test that reads the
    /// whole queue.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn download_snapshot(&self) -> Result<crate::DownloadSnapshot, TransferError> {
        Ok(self.downloads.snapshot().await?)
    }

    /// Follow every entry of the download queue, for a test that waits on
    /// the whole queue.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_download_snapshot(
        &self,
    ) -> coven::LiveQuery<crate::DownloadSnapshot, bae_store::DbError> {
        self.downloads.subscribe()
    }

    /// Follow one window of the download queue's entries as the Downloads
    /// pane draws them: the entries from one on, in the order queued.
    pub fn subscribe_download_window(
        &self,
        initial: bae_store::ListWindow,
    ) -> coven::ReconfigurableLiveQuery<
        bae_store::ListWindow,
        bae_store::WindowRead<crate::DownloadRow>,
        bae_store::DbError,
    > {
        self.downloads.subscribe_window(initial)
    }

    /// Follow how many downloads the queue holds.
    pub fn subscribe_download_row_count(&self) -> coven::LiveQuery<u64, bae_store::DbError> {
        self.downloads.subscribe_row_count()
    }

    /// Follow how many downloads come before the row at `key`.
    pub fn subscribe_download_position(
        &self,
        key: bae_store::list_windows::OrderKey,
    ) -> coven::ReconfigurableLiveQuery<bae_store::list_windows::OrderKey, u64, bae_store::DbError>
    {
        self.downloads.subscribe_position(key)
    }

    /// The key of the download at `position`, or of the last one; `None`
    /// for an empty queue.
    pub async fn download_key_at(
        &self,
        position: u64,
    ) -> Result<Option<bae_store::list_windows::OrderKey>, bae_store::DbError> {
        self.downloads.key_at(position).await
    }

    /// Follow how many downloads are in each phase, and whether the queue is
    /// paused: what the Downloads pane's controls show of them.
    pub fn subscribe_download_counts(
        &self,
    ) -> coven::LiveQuery<crate::ReleaseQueueCounts, bae_store::DbError> {
        self.downloads.subscribe_counts()
    }

    /// Hear how far the active download has come (a pin's bytes, or a
    /// move-to-this-device's), by release, and each change to it.
    pub fn watch_download_transfers(
        &self,
    ) -> crate::ReleaseTransfersWatch<crate::DownloadTransfer> {
        self.downloads.watch_transfers()
    }

    /// Read the export queue now: each entry with its release, and the active
    /// entry with the percent it has reached.
    #[cfg(desktop)]
    pub async fn output_snapshot(&self) -> Result<crate::OutputSnapshot, TransferError> {
        // The table first: every export it reads as active has its percent
        // held from before it started until after it stops.
        let snapshot = self.outputs.snapshot().await?;
        snapshot.with_progress(&self.outputs.active_progress()).ok_or_else(|| {
            TransferError::Internal(
                "an export the queue reads as active has no percent".to_string(),
            )
        })
    }

    /// Follow every entry of the export queue, for a test that waits on the
    /// whole queue.
    #[cfg(all(desktop, any(test, feature = "test-utils")))]
    pub fn subscribe_output_snapshot(
        &self,
    ) -> coven::LiveQuery<crate::OutputPhaseSnapshot, bae_store::DbError> {
        self.outputs.subscribe()
    }

    /// Hear the percent the active export has reached, by release, and each
    /// change to it.
    #[cfg(desktop)]
    pub fn watch_output_transfers(&self) -> crate::ReleaseTransfersWatch<u8> {
        self.outputs.watch_transfers()
    }

    /// Hold each run of a pin's query of which of its release's files are
    /// kept until the returned guard drops, for a test that needs the
    /// query's timing.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn hold_pin_reads_for_test(&self) -> Held {
        self.pin_reads_hold.hold()
    }

    /// The download queue itself, for a test that queues or moves an entry
    /// the way only the worker does.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn downloads_for_test(&self) -> &Downloads {
        &self.downloads
    }

    /// The export queue itself, for a test that reads its table.
    #[cfg(all(desktop, any(test, feature = "test-utils")))]
    pub fn outputs_for_test(&self) -> &Outputs {
        &self.outputs
    }

    /// The plan of a pin of the release, as the download worker reads it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn pin_plan_for_test(&self, release_id: &str) -> pin_transfer::PinPlan {
        let files = self.find_files_to_pin(release_id).await.unwrap();
        pin_transfer::ReleaseTransfer::new(self.clone(), release_id.to_string())
            .start(files)
            .unwrap()
    }

    /// Run the pin of `plan` as the download worker does, ending `entry` in
    /// the write that pins the release's files, for a test that drives a
    /// pin without the worker.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn pin_release_files_for_test(
        &self,
        release: &str,
        plan: &pin_transfer::PinPlan,
        entry: crate::ActiveEntry<crate::DownloadRequest>,
        on_progress: impl FnMut(crate::DownloadTransferProgress) + Send,
    ) -> Result<crate::Finished, TransferError> {
        self.pin_release_files_with_progress(release, plan, entry, on_progress).await
    }

    /// Drain a pin's progress `feed` as the download worker does, for a
    /// test that reports a pin itself.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn drive_pin_for_test(
        &self,
        release_id: &str,
        feed: pin_transfer::TransferProgressFeed,
    ) -> Result<(), TransferError> {
        self.drive_pin(release_id, feed).await
    }
}
