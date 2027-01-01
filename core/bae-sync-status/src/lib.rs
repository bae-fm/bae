//! The sync status as the status line and the activity list show it: coven's
//! sync state joined, in one statement, to the file its failure is about,
//! what a retry would do and why this device's last start failed, behind the
//! `SyncStatus` owner; and the full disk that stopped a write nobody waited
//! for.

pub mod full_disk;
pub use full_disk::FullDiskWriter;
mod pending_item;
pub use pending_item::{FileProblem, PendingItem, PendingSubjectName, PendingWait};
pub mod sync_status;
pub use sync_status::{
    s3_location, storage_setup_finishing, storage_setup_share, subscribe_sync_status,
    sync_status_on, AccessKeyOutcome, Barriers, CloudHome, ComputerAtRelay, CopyBehind,
    CopyBehindError, CopyResetNotice, DeviceAtRelay, KeepingComputer, KeepingHere, KeptBy,
    PhoneVouch, Relay, RelaySwitch, S3ConfigData, SetupCallError, SetupDismissError,
    StorageSetupState, SyncRetryOutcome, SyncStatus, SyncStatusSnapshot, VouchStanding,
};
mod sync_shown;
pub use sync_shown::{
    StoredAt, SyncCauseLine, SyncFix, SyncResetCause, SyncShown, SyncStatusWord, SyncTone,
};

#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));
