//! The import list's view and count subscriptions.

use crate::lists::{BridgeImportListCount, ListCount, ListRows};
use crate::types::BridgeImportListItem;
use bae_store::live_query::LiveValues;

list_view_subscription! {
    ImportListViewSubscription => BridgeImportListWindow,
    rows: ListRows => Vec<BridgeImportListItem>,
    converted by |items: ListRows| {
        items.into_iter().map(BridgeImportListItem::from_core).collect::<Vec<_>>()
    }
}

pulled_read! {
    /// The list's counts, read live.
    ImportListCountSubscription: LiveValues<ListCount> => BridgeImportListCount,
    converted by BridgeImportListCount::from_core,
    built by list_count
}
