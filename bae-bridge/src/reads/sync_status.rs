//! The sync status as the Sync page and the status line show it: one live
//! read of coven's sync state beside what the library holds, which the sync
//! status domain states whole.

use crate::types::BridgeUndoneStorageSetup;
use bae_bridge_shared::{BridgeError, BridgeSyncShown};
use bae_store::{DbError, Store};
use bae_sync_status::sync_status::fragments::CurrentSyncStatus;
use bae_sync_status::StorageSetupState;

// The sync status as the apps get it.
coven::read!(
    SyncStatusShown
    record Option<BridgeSyncStatusSnapshot> {
        shown: bae_bridge_shared::BridgeSyncShown = crate::reads::sync_status::shown(current)?,
        setup_running: bool = crate::reads::sync_status::setup_running(current)?,
        has_cloud_home: bool = crate::reads::sync_status::has_cloud_home(current)?,
        undone_setup: Option<crate::types::BridgeUndoneStorageSetup> =
            crate::reads::sync_status::undone_setup(current)?,
    },
    r#"
    SELECT current.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
"#
);

/// The top block of the Sync page.
pub(crate) fn shown(current: CurrentSyncStatus) -> Result<BridgeSyncShown, DbError> {
    Ok(BridgeSyncShown::from_core(current.into_snapshot()?.shown()))
}

pub(crate) fn setup_running(current: CurrentSyncStatus) -> Result<bool, DbError> {
    Ok(setup_runs(&current.into_snapshot()?.storage_setup))
}

pub(crate) fn has_cloud_home(current: CurrentSyncStatus) -> Result<bool, DbError> {
    Ok(current.into_snapshot()?.has_cloud_home())
}

pub(crate) fn undone_setup(
    current: CurrentSyncStatus,
) -> Result<Option<BridgeUndoneStorageSetup>, DbError> {
    Ok(undone(current.into_snapshot()?.storage_setup))
}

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
        SyncStatusShownRow::records(rows)?
            .ok_or_else(|| DbError::unreadable("the sync status", "no row"))
    })
}
