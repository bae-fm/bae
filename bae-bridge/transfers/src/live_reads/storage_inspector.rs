//! The Storage Manager inspector's live reads.

use super::*;
use crate::reads::storage_inspector;
use bae_bridge_shared::live_reads::detail_read;
use bae_store::Store;

/// The Storage Manager inspector's release as it changes, the one release the
/// list has among the selected ones of the request the subscription is set to:
/// its files, each beside its download and its upload while one waits, and its
/// entry in the download, export and upload queues. A change that leaves what it
/// shows as it was sends nothing; how fast its uploads and downloads go are
/// their transfers. Another selection, filter or search is a new request on the
/// same read.
pub fn subscribe_storage_inspector(
    library: &LibraryManager,
    store: &Store,
) -> bae_bridge_shared::live_reads::LiveDetail<
    crate::types::BridgeStorageInspector,
    crate::types::BridgeStorageInspectorRequest,
> {
    detail_read(library, storage_inspector::subscribe_storage_inspector(store, None), |inspector| {
        inspector
    })
}

/// Returns the release file whose id the subscription is set to, as the
/// Storage Manager inspector's file details show it, and sends it again each
/// time it changes. The read sends none while the library holds no file with
/// that id. To read another file, the caller sets a new id on the same
/// subscription.
pub fn subscribe_storage_file(
    library: &LibraryManager,
    store: &Store,
) -> bae_bridge_shared::live_reads::LiveDetail<bae_bridge_shared::BridgeFile> {
    detail_read(library, storage_inspector::subscribe_storage_file(store, None), |file| file)
}
