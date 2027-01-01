//! The Storage Manager: its window, table, inspector, footer and toolbar, and the actions on releases' files
//! that its rows and the album page run.

mod commands;
mod failed_transfer_row;
mod file_details;
mod file_row;
mod inspector;
mod move_failure_notice;
mod move_to_cloud_confirmation;
mod original_notice;
mod output_folder_file;
mod output_row;
mod queue_pause_button;
mod queue_row;
mod storage_action_runner;
mod storage_action_targets;
mod storage_bar_look;
mod storage_footer;
mod storage_toolbar;
mod storage_window;
mod table;
mod transfer_queue_rate;
mod transfer_readout;
mod transfer_summary;
mod unpin_confirmation;

pub use commands::{CommandCall, ReleaseCommand, StorageInspectorCommands};
pub use failed_transfer_row::{
    notice_details, FailedTransfer, FailedTransferFocus, GpuiFailedTransferRow,
};
pub use file_details::GpuiFileDetails;
pub use file_row::{FilePlace, FileShares, GpuiFileRow};
pub use inspector::{GpuiStorageInspector, StorageInspectorServices};
pub use move_failure_notice::MoveFailureNotice;
pub use move_to_cloud_confirmation::move_to_cloud_confirmation;
pub use original_notice::OriginalNotice;
pub use output_folder_file::OutputFolderFile;
pub use output_row::{ExportPercentLabel, GpuiOutputRow};
pub use queue_pause_button::{
    QueuePauseButton, QueuePausePlacement, QueuePauses, StorageQueueKind,
};
pub use queue_row::QueueRow;
pub use storage_action_runner::{ChooseFolder, ShowOriginal, StorageActionRunner};
pub use storage_action_targets::StorageActionTargets;
pub use storage_bar_look::StorageBarLook;
pub use storage_footer::{GpuiStorageFooter, StorageSummary};
pub use storage_toolbar::{GpuiStorageToolbar, StorageToolbarHandlers, StorageToolbarState};
pub use storage_window::{GpuiStorageWindow, StorageWindowApp, StorageWindowLibrary};
pub use table::{table_row_height, GpuiTable, RowActions, TableHandlers, TableParts};
pub use transfer_queue_rate::{GpuiTransferQueueRate, QueueStores, TransferQueue};
pub use transfer_readout::{
    GpuiTransferReadout, ReleaseTransferSource, StorageTransferKind, TransferDetail,
    TransferReading,
};
pub use transfer_summary::GpuiTransferSummary;
pub use unpin_confirmation::{unpin_confirmation, PendingUnpin, UnpinAnswered};
