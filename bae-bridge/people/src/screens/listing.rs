//! The list view of a person page's section with what the catalogs list.

use crate::types::BridgeListedRows;

bae_bridge_shared::list_view_subscription! {
    PersonListingViewSubscription => BridgePersonListingView,
    handle: bae_bridge_shared::lists::view::ListViewHandle<BridgeListedRows>,
    fields of window: BridgeListedRows {
        rows: BridgeListedRows = window.rows,
    }
}
