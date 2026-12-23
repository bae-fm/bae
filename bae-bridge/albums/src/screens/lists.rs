//! The album area's list view, page and count subscriptions.

use crate::lists::{
    BridgeAlbumCard, BridgeAlbumDetailRow, BridgeAlbumsListCount, BridgeAlbumsListRows,
};

list_view_subscription! {
    AlbumsListViewSubscription => BridgeAlbumsListView,
    handle: crate::lists::ListViewHandle,
    fields of window: crate::lists::ViewRows {
        rows: BridgeAlbumsListRows = window.rows,
        detail_rows: Vec<BridgeAlbumDetailRow> = window.detail_rows,
    }
}

#[uniffi::export]
impl AlbumsListViewSubscription {
    /// The cards of the albums whose details the album grid shows. Each value
    /// that answers for them says in `detail_rows` which of its rows each one
    /// is, in this order. The artist and composer lists mark no row.
    pub fn set_detail_cards(&self, cards: Vec<BridgeAlbumCard>) {
        self.inner.set_marks(cards);
    }
}

pulled_read! {
    /// The rows of one page, read live.
    AlbumsListPageSubscription: bae_store::live_query::LiveValues<BridgeAlbumsListRows> => BridgeAlbumsListRows,
    converted by std::convert::identity,
    built by list_page
}

pulled_read! {
    /// How many rows the list has and how many items they show.
    AlbumsListCountSubscription: bae_store::live_query::LiveValues<BridgeAlbumsListCount> => BridgeAlbumsListCount,
    converted by std::convert::identity,
    built by list_count
}
