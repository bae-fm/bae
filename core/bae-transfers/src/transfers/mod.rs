//! The owner of the library's transfers: moves of releases to the cloud,
//! pins, unpins and moves to this device, which coven does and bae asks for,
//! and on desktop the export and save queue, which it runs one release at a
//! time, and the one-track save. It runs the queue's worker and every file
//! operation it starts until the library closes.

use std::future::Future;

use bae_diagnostics::{Diagnostics, OwnedTasks, TelemetryEvent};
#[cfg(desktop)]
use bae_records::{CoverCopy, DbRelease};
use bae_types::release_storage::ReleaseStorageAction;
#[cfg(desktop)]
use std::path::Path;

use bae_store::Store;
#[cfg(desktop)]
use bae_util::running_shares::{RunningShares, ShownRun};
use bae_util::task_failure::Bug;
use coven::ClockRef;
use tokio_util::sync::CancellationToken;

#[cfg(desktop)]
use crate::output_queue::{Outputs, RunningOp};

mod download_progress;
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
#[cfg(desktop)]
mod save;
#[cfg(desktop)]
mod save_encoder;
mod uploads;
mod watches;

pub use error::{SaveIoError, TransferError, TransferWork};
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub use save::saved_credits;
pub use uploads::{RefusedUpload, UploadReleasesOutcome};

/// The library's transfers over its store. Clones share the export queue and
/// the tasks.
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
    #[cfg(desktop)]
    runtime: tokio::runtime::Handle,
    /// The export queue's worker, the followers of coven's downloads and the
    /// file operations, which closing the transfers ends and waits for.
    tasks: OwnedTasks,
    /// How far the release that coven downloads has come: a pin's bytes, or a
    /// move's to this device.
    download_transfers: crate::ReleaseTransfers<crate::DownloadTransfer>,
    /// The "Export…" and save queue: its table, which the inspector reads, and
    /// the percent its active output has reached. Emptied as the library
    /// opens. An output changes no release state: it only reads, and writes
    /// to a folder the person chose.
    #[cfg(desktop)]
    outputs: Outputs,
    /// How far each running save of one track has got, by the track's id; of
    /// two saves of one track, the one that started last.
    #[cfg(desktop)]
    track_saves: RunningShares<String>,
}

impl std::fmt::Debug for Transfers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transfers").field("store", &self.store).finish_non_exhaustive()
    }
}

impl Transfers {
    /// Open the transfers over the library's store: coven moves files as this
    /// device's preferences say, and bae follows its downloads on `runtime`.
    /// The export queue opens empty and running, and its worker starts.
    /// `closing` ends their tasks when it is cancelled, and [`Self::close`]
    /// waits for them.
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
        // The library opens with the export queue empty and running, before
        // its worker starts.
        #[cfg(desktop)]
        store.call(crate::output_queue::tables::clear_outputs_on).await?;
        // Before sync starts, so bae hears each download that ends from then.
        let download_ends = store.subscribe_download_ends()?;
        let transfers = Self {
            download_transfers: crate::ReleaseTransfers::new(),
            #[cfg(desktop)]
            outputs: Outputs::new(store.clone()),
            #[cfg(desktop)]
            track_saves: RunningShares::new(ShownRun::LastStarted),
            tasks: OwnedTasks::new(diagnostics.clone(), runtime.clone(), closing),
            store,
            #[cfg(desktop)]
            preferences,
            records,
            clock,
            #[cfg(desktop)]
            files,
            diagnostics,
            #[cfg(desktop)]
            runtime,
        };
        transfers.start_tasks(download_ends).expect("transfers being opened have not closed");
        Ok(transfers)
    }

    fn start_tasks(&self, download_ends: coven::DownloadEnds) -> Result<(), TransferError> {
        self.spawn_task("record the ends of downloads", |transfers| {
            transfers.record_download_ends(download_ends)
        })?;
        self.spawn_task("follow the running download", Self::follow_running_download)?;
        #[cfg(desktop)]
        self.spawn_task("output queue worker", |transfers| async move {
            transfers.run_output_worker().await;
        })?;
        Ok(())
    }

    fn spawn_task<F, Fut>(&self, name: &'static str, task: F) -> Result<(), TransferError>
    where
        F: FnOnce(Self) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        // The export worker goes on after an entry's own panic, which fails that
        // entry, so what reaches here is a panic in a task's reads and writes of
        // the store: reported, and the task then stops until the library opens
        // again.
        Ok(self.tasks.spawn_supervised(name, task(self.clone()), |_| {})?)
    }

    /// End the tasks and every file operation, and wait for each
    /// to be gone, with whatever it held. A file operation's own rollback
    /// runs before this returns.
    pub async fn close(&self) {
        self.tasks.close().await;
    }

    /// Run `task` on the runtime and hand how it ended, its value or its
    /// panic, reported first, to `end` ([`Diagnostics::spawn_ending`]). The
    /// running operation a cancel aborts, whose outcome is what `end`
    /// returned.
    #[cfg(desktop)]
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

    /// The export queue's own table failed to read or write in its worker,
    /// which has nobody to tell: the worker waits for the next command.
    #[cfg(desktop)]
    fn report_queue_store_failure(&self, error: &bae_store::DbError) {
        self.diagnostics.report_failure("read or write the export queue's table", error);
    }

    /// Hear how far the active download has come (a pin's bytes, or a
    /// move-to-this-device's), by release, and each change to it.
    pub fn watch_download_transfers(
        &self,
    ) -> crate::ReleaseTransfersWatch<crate::DownloadTransfer> {
        self.download_transfers.watch()
    }

    /// Read the export queue now: each entry with its release, and the active
    /// entry with the percent it has reached.
    #[cfg(desktop)]
    pub async fn output_snapshot(&self) -> Result<crate::OutputSnapshot, TransferError> {
        // The table first: every export it reads as active has its percent
        // held from before it started until after it stops.
        let snapshot = self.outputs.snapshot().await?;
        snapshot.with_percents(&self.outputs.active_percents()).ok_or_else(|| {
            TransferError::Internal(
                "an export the queue reads as active has no percent".to_string(),
            )
        })
    }

    /// Follow every download of the library, for a test that waits on them.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_downloads(
        &self,
    ) -> coven::LiveQuery<Vec<crate::download_rows::ListedDownload>, bae_store::DbError> {
        crate::download_rows::subscribe_downloads(&self.store)
    }

    /// Hear each download that ends from now on, for a test that waits until
    /// coven is done with one.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_download_ends(&self) -> Result<coven::DownloadEnds, bae_store::DbError> {
        self.store.subscribe_download_ends()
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

    /// The export queue itself, for a test that reads its table.
    #[cfg(all(desktop, any(test, feature = "test-utils")))]
    pub fn outputs_for_test(&self) -> &Outputs {
        &self.outputs
    }
}

/// How a file operation the task set ran ends for its caller: its result,
/// or a panic in it as something that went wrong. A file operation owns its
/// rollback even when its caller disappears, so it runs on the task set
/// ([`OwnedTasks::run_tracked`]), handed a token of its own that closing the
/// transfers cancels. bae logs a failed one.
fn file_operation_end<T>(
    name: &'static str,
) -> impl FnOnce(Result<Result<T, TransferError>, Bug>) -> Result<T, TransferError> {
    move |caught| {
        let result = caught.unwrap_or_else(|bug| Err(bug.into()));
        if let Err(error) = &result {
            tracing::error!(operation = name, %error, "file operation failed");
        }
        result
    }
}
