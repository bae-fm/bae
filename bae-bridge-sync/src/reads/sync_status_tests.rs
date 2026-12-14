//! The sync status as the apps get it.

use super::*;

/// A setup that ended undone crosses with the operation that dismisses it
/// and its own line; one running crosses as the status naming it.
#[test]
fn a_storage_setup_crosses_undone_or_running() {
    let snapshot = |storage_setup| bae_sync_status::SyncStatusSnapshot {
        error: None,
        coven: coven::SyncStatus { state: coven::SyncState::NotSynced, last_synced: None },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: Some(storage_setup),
        location: None,
    };
    let undone = bae_sync_status::StorageSetupState::Undone {
        operation: coven::OperationId(7),
        why: bae_diagnostics::UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::StorageSetupUndone,
            "bae stopped before the setup could finish",
        ),
    };

    let ended = snapshot(undone);
    let shown = bae_bridge_shared::BridgeSyncShown::from_core(ended.shown());
    assert!(!ended.has_cloud_home(), "an undone setup leaves the library with no cloud home");
    assert!(!setup_runs(&ended.storage_setup));
    let Some(BridgeUndoneStorageSetup {
        operation: 7,
        error: bae_bridge_shared::BridgeError::Diagnostic { category, .. },
    }) = super::undone(ended.storage_setup)
    else {
        panic!("the undone setup crosses with its operation and why");
    };
    assert_eq!(category, bae_bridge_shared::BridgeErrorCategory::StorageSetupUndone);
    assert_eq!(shown.status, bae_bridge_shared::BridgeSyncStatusWord::NotSynced);

    let running = snapshot(bae_sync_status::StorageSetupState::Running);
    let shown = bae_bridge_shared::BridgeSyncShown::from_core(running.shown());
    assert!(running.has_cloud_home(), "a running setup counts as a cloud home");
    assert!(setup_runs(&running.storage_setup));
    assert!(super::undone(running.storage_setup).is_none());
    assert_eq!(shown.status, bae_bridge_shared::BridgeSyncStatusWord::SettingUpStorage);
}
