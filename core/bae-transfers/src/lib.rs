//! The transfer queues: downloading releases to keep on this device or to
//! make them local, and exporting and saving them to a folder. Each queue is a
//! table of this device's, drained one release at a time by its owner
//! ([`QueuedReleases`]), each entry ended in the write that does its work.
//! [`Transfers`] owns the queues, runs their workers, and moves releases to
//! the cloud, pins, unpins and saves them.

pub mod download_batch;
pub mod download_entry;
mod download_snapshot;
pub mod file_downloads;
pub mod file_progress;
mod file_transfers;
mod outbox_watch;
mod output_snapshot;
pub mod queue_counts;
pub mod queued_releases;
mod release_change;
mod release_queue;
mod release_transfers;
pub mod storage_actions;
pub mod storage_moves;
mod transfers;
mod upload_progress;
mod upload_throughput;

pub use download_entry::{
    AwaitedOriginal, DownloadEntry, DownloadKind, DownloadStep, PendingDownloadStep,
    StoredDownloadStep,
};
pub use download_snapshot::{
    DownloadPhase, DownloadProgressError, DownloadRate, DownloadRequest, DownloadTransfer,
    DownloadTransferProgress, MoveToThisDeviceTransferProgress, MoveToThisDeviceTransfers,
};
#[cfg(any(test, feature = "test-utils"))]
pub use download_snapshot::{DownloadSnapshot, QueuedPin};
pub use file_transfers::{FileTransferChange, FileTransfersWatch};
pub use outbox_watch::{
    OutboxTransfers, OutboxTransfersWatch, ReleaseUploadTransfer, UploadTransfer,
};
#[cfg(any(test, feature = "test-utils"))]
pub use output_snapshot::OutputPhaseSnapshot;
pub use output_snapshot::{
    OutputEntry, OutputKind, OutputPhase, OutputPhaseRow, OutputRequest, OutputSnapshot,
    OutputState,
};
pub use queued_releases::tables;
use queued_releases::QueuedReleases;
pub use queued_releases::{ActiveEntry, BoxedOp, Finished, RunningOp};
pub use release_change::ReleaseChange;
pub use release_queue::{
    transfer_summary, QueueWait, QueuedRelease, ReleaseQueueCounts, ReleaseQueueOp,
    ReleaseQueueProgress, ReleaseQueueRow, TransferCount, TransferStage,
};
#[cfg(any(test, feature = "test-utils"))]
pub use release_queue::{ReleaseQueueEntry, ReleaseQueueState};
pub use release_transfers::{ReleaseTransfers, ReleaseTransfersWatch};
pub use storage_actions::{DbStorageActionFlags, DbStorageActions};
pub use storage_moves::StorageMoveError;
#[cfg(any(test, feature = "test-utils"))]
pub use transfers::pin_transfer::{TransferProgress, TransferProgressFeed};
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub use transfers::saved_credits;
pub use transfers::{RefusedUpload, SaveIoError, TransferError, Transfers, UploadReleasesOutcome};
pub use upload_progress::UploadBar;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));

/// The schema this crate's tests open their stores on: records' and release
/// storage's parts, preferences' (the save presets a queued save names) and
/// the transfers'.
#[cfg(test)]
static TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
        bae_store::SCHEMA_PARTS,
        bae_records::SCHEMA_PARTS,
        bae_preferences::SCHEMA_PARTS,
        SCHEMA_PARTS,
    ]);
    &SCHEMA
};

/// The download queue, of pins and moves-to-this-device: its table, and the bytes its
/// active download has moved.
pub type Downloads = QueuedReleases<DownloadRequest, DownloadTransfer>;
/// The export and save queue: its table, and the percent its active one has
/// reached.
#[cfg(desktop)]
pub type Outputs = QueuedReleases<OutputRequest, u8>;
