//! The album area's list view, page and count subscriptions.

use crate::lists::{BridgeAlbumsListCount, BridgeAlbumsListRows, ListCount};

list_view_subscription! {
    AlbumsListViewSubscription => BridgeAlbumsListView,
    rows: BridgeAlbumsListRows => BridgeAlbumsListRows,
    converted by std::convert::identity
}

pulled_read! {
    /// The rows of one page, read live.
    AlbumsListPageSubscription: bae_store::live_query::LiveValues<BridgeAlbumsListRows> => BridgeAlbumsListRows,
    converted by std::convert::identity,
    built by list_page
}

pulled_read! {
    /// How many rows the list has and how many items they show.
    AlbumsListCountSubscription: bae_store::live_query::LiveValues<ListCount> => BridgeAlbumsListCount,
    converted by |ListCount { rows, items, extra }| BridgeAlbumsListCount { rows, items, extra },
    built by list_count
}
