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
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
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
    assert_eq!(ended.cloud_home(), bae_sync_status::CloudHome::Absent);
    assert!(!setup_runs(&ended.storage_setup));
    let Some(BridgeUndoneStorageSetup {
        operation: 7,
        error: bae_bridge_shared::BridgeError::Diagnostic { category, .. },
    }) = super::undone(ended.storage_setup)
    else {
        panic!("the undone setup crosses with its operation and why");
    };
    assert_eq!(category, bae_bridge_shared::BridgeErrorCategory::StorageSetupUndone);
    assert_eq!(shown.status.key, "core.sync.status.not_synced");

    let running = snapshot(bae_sync_status::StorageSetupState::Running);
    let shown = bae_bridge_shared::BridgeSyncShown::from_core(running.shown());
    assert_eq!(running.cloud_home(), bae_sync_status::CloudHome::SettingUp);
    assert!(setup_runs(&running.storage_setup));
    assert!(super::undone(running.storage_setup).is_none());
    assert_eq!(shown.status.key, "core.sync.setting_up_storage");
}
