//! The Storage Manager's list as the integration tests read it: a window of
//! its rows, its count and its selection, each a live read of its own.

use bae_bridge_shared::BridgeSortDirection;
use bae_bridge_transfers::lists::{ListRows, ListWindowValue, LiveListWindow};
use bae_bridge_transfers::{
    BridgeStorageFilter, BridgeStorageRow, BridgeStorageSort, BridgeStorageSortField,
    BridgeTransfersListCount, TransfersServices,
};
use bae_store::live_query::LiveValues;
use bae_store::ListWindow;

/// The list ordered by album title, ascending.
pub(crate) fn by_title() -> BridgeStorageSort {
    BridgeStorageSort {
        field: BridgeStorageSortField::AlbumTitle,
        direction: BridgeSortDirection::Ascending,
    }
}

/// The window of up to `limit` rows from the top of the list under `sort` and
/// `filter`, nothing searched.
pub(crate) fn storage_top(
    services: &TransfersServices,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    limit: u64,
) -> LiveListWindow {
    services.subscribe_storage_window(sort, filter, "", ListWindow::top(limit))
}

/// How many rows the list under `filter` holds, and their total size.
pub(crate) fn storage_count(
    services: &TransfersServices,
    filter: BridgeStorageFilter,
) -> LiveValues<BridgeTransfersListCount> {
    services.subscribe_storage_count(filter, "")
}

/// The rows a delivered window holds.
pub(crate) fn storage_rows(value: &ListWindowValue) -> &[BridgeStorageRow] {
    match &value.rows {
        ListRows::Storage { rows } => rows,
        _ => panic!("the Storage Manager's window holds its rows"),
    }
}

/// The selection of the list under `filter`, nothing searched. The selection
/// is empty until the test sets one.
pub(crate) fn storage_selection(
    services: &TransfersServices,
    filter: BridgeStorageFilter,
) -> bae_bridge_transfers::live_reads::LiveStorageSelection {
    services.subscribe_storage_selection(filter, "")
}
