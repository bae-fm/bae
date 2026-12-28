//! The Storage Manager inspector's detail reads, each read live through one
//! subscription that the view moves to what it shows.

use bae_bridge_shared::detail_subscription;

#[cfg(desktop)]
detail_subscription! {
    object: StorageInspectorSubscription,
    built by storage_inspector,
    snapshot: BridgeStorageInspectorSnapshot,
    record: crate::types::BridgeStorageInspector,
    id: crate::types::BridgeStorageInspectorRequest = crate::types::BridgeStorageInspectorRequest,
}

#[cfg(desktop)]
detail_subscription! {
    object: StorageFileSubscription,
    built by storage_file,
    snapshot: BridgeStorageFileSnapshot,
    record: bae_bridge_shared::BridgeFile,
    id: String = String,
}
