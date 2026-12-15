//! The Storage Manager inspector's detail reads, each read live through one
//! subscription whose id the view changes when it shows another item.

use bae_bridge_shared::detail_subscription;

#[cfg(desktop)]
detail_subscription! {
    object: StorageInspectorSubscription,
    built by storage_inspector,
    snapshot: BridgeStorageInspectorSnapshot,
    record: crate::types::BridgeStorageInspector,
    id: String = String,
}

#[cfg(desktop)]
detail_subscription! {
    object: StorageFileSubscription,
    built by storage_file,
    snapshot: BridgeStorageFileSnapshot,
    record: bae_bridge_shared::BridgeFile,
    id: String = String,
}
