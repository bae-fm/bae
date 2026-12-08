//! The sync status as the status line and the activity list show it: coven's
//! sync state joined, in one statement, to the file its failure is about,
//! what a retry would do and why this device's last start failed, behind the
//! `SyncStatus` owner.

mod pending_item;
pub use pending_item::{FileProblem, PendingItem, PendingSubjectName, PendingWait};
pub mod sync_status;
pub use sync_status::{
    copy_behind, subscribe_sync_status, sync_status_on, CopyResetNotice, SetupDismissError,
    StorageSetupState, SyncRetryOutcome, SyncStatus, SyncStatusSnapshot,
};
mod setup_calls;
pub use setup_calls::{
    s3_location, storage_setup_finishing, storage_setup_share, AccessKeyOutcome, S3ConfigData,
    SetupCallError,
};
mod sync_shown;
pub use sync_shown::{SyncCauseLine, SyncFix, SyncShown, SyncStatusWord, SyncTone};

#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));
