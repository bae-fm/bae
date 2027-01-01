//! The sync status as the Sync page and the status line show it: one live
//! read of coven's sync state beside what the library holds, which the sync
//! status domain states whole.

use crate::types::{BridgeCloudHome, BridgeSyncStatusSnapshot, BridgeUndoneStorageSetup};
use bae_bridge_shared::{BridgeError, BridgeSyncShown};
use bae_store::{exactly_one, DbError, Store};
use bae_sync_status::StorageSetupState;

// The sync status as the apps get it.
coven::read!(
    SyncStatusShown,
    r#"
    SELECT current.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
"#
);

/// Whether `setup` is a storage setup that runs.
pub(crate) fn setup_runs(setup: &Option<StorageSetupState>) -> bool {
    *setup == Some(StorageSetupState::Running)
}

/// `setup` as the apps get it, where it ended undone.
pub(crate) fn undone(setup: Option<StorageSetupState>) -> Option<BridgeUndoneStorageSetup> {
    match setup {
        Some(StorageSetupState::Undone { operation, why }) => Some(BridgeUndoneStorageSetup {
            operation: operation.0,
            error: BridgeError::from_core(why),
        }),
        Some(StorageSetupState::Running) | None => None,
    }
}

/// Follow the sync status.
pub(crate) fn subscribe_sync_status(
    store: &Store,
) -> coven::LiveQuery<BridgeSyncStatusSnapshot, DbError> {
    store.subscribe(SyncStatusShownParams {}).process(|rows| {
        let row = exactly_one::<SyncStatusShownParams, _>(rows)?;
        let snapshot = row.current.into_snapshot()?;
        Ok(BridgeSyncStatusSnapshot {
            shown: BridgeSyncShown::from_core(snapshot.shown()),
            setup_running: setup_runs(&snapshot.storage_setup),
            cloud_home: BridgeCloudHome::from_core(snapshot.cloud_home())?,
            undone_setup: undone(snapshot.storage_setup),
        })
    })
}

#[cfg(test)]
#[path = "sync_status_tests.rs"]
mod tests;
