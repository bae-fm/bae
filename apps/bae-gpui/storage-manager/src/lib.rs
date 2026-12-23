//! The Storage Manager: its footer and toolbar, and the actions on releases' files that its
//! rows and the album page run.

mod move_to_cloud_confirmation;
mod output_folder_file;
mod queue_pause_button;
mod storage_action_runner;
mod storage_action_targets;
mod storage_bar_look;
mod storage_footer;
mod storage_toolbar;
mod transfer_queue_rate;
mod unpin_confirmation;

pub use move_to_cloud_confirmation::move_to_cloud_confirmation;
pub use output_folder_file::OutputFolderFile;
pub use queue_pause_button::{
    QueuePauseButton, QueuePausePlacement, QueuePauses, StorageQueueKind,
};
pub use storage_action_runner::{ChooseFolder, FolderAnswer, StorageActionRunner};
pub use storage_action_targets::StorageActionTargets;
pub use storage_bar_look::StorageBarLook;
pub use storage_footer::{GpuiStorageFooter, StorageSummary};
pub use storage_toolbar::{GpuiStorageToolbar, StorageToolbarHandlers, StorageToolbarState};
pub use transfer_queue_rate::{GpuiTransferQueueRate, QueueStores, TransferQueue};
pub use unpin_confirmation::{unpin_confirmation, PendingUnpin, UnpinAnswered};
