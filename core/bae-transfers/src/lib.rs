//! The library's transfers. coven does the work and keeps the state of each
//! upload and each download, of a pin or a move to this device: bae asks for
//! them and reads coven's rows. Exporting and saving a release to a folder are
//! a queue of bae's own ([`output_queue`]), a table of this device's drained
//! one release at a time by its owner, each entry ended in the write that does
//! its work. [`Transfers`] asks coven, runs the export queue, and unpins and
//! saves releases.

mod download_asks;
pub mod download_entry;
pub mod download_rows;
mod download_snapshot;
pub mod file_downloads;
pub mod file_progress;
mod file_transfers;
mod outbox_watch;
#[cfg(desktop)]
pub mod output_queue;
pub mod output_rows;
mod output_snapshot;
pub mod queue_counts;
mod release_change;
mod release_queue;
mod release_transfers;
pub mod storage_actions;
pub mod storage_moves;
mod transfers;
mod upload_progress;
mod upload_throughput;

#[cfg(any(test, feature = "test-utils"))]
pub use download_asks::queue_pins_of_file_on;
pub use download_asks::DownloadRefusal;
pub use download_entry::{AwaitedOriginal, DownloadEntry, DownloadStep, PendingDownloadStep};
pub use download_snapshot::{
    DownloadRate, DownloadTransfer, DownloadTransferProgress, MoveToThisDeviceFileProgress,
    MoveToThisDeviceTransferProgress, MoveToThisDeviceTransfers,
};
pub use file_transfers::{FileTransferChange, FileTransfersWatch};
pub use outbox_watch::{
    OutboxTransfers, OutboxTransfersWatch, ReleaseUploadTransfer, UploadTransfer,
};
#[cfg(desktop)]
pub use output_snapshot::OutputPhaseSnapshot;
pub use output_snapshot::{
    OutputEntry, OutputKind, OutputPhase, OutputPhaseRow, OutputRequest, OutputSnapshot,
    OutputState,
};
pub use release_change::ReleaseChange;
pub use release_queue::{
    transfer_summary, QueueWait, QueuedRelease, ReleaseQueueProgress, TransferCount, TransferStage,
};
pub use release_transfers::{ReleaseTransfers, ReleaseTransfersWatch};
pub use storage_actions::{DbStorageActionFlags, DbStorageActions};
pub use storage_moves::StorageMoveError;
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
