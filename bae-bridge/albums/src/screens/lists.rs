//! The album area's list view, page and count subscriptions.

use crate::lists::{
    BridgeAlbumCard, BridgeAlbumMarkedRow, BridgeAlbumsListCount, BridgeAlbumsListRows,
};
use bae_bridge_album_grid::BridgeAlbumGridWindowGroup;

list_view_subscription! {
    AlbumsListViewSubscription => BridgeAlbumsListView,
    handle: crate::lists::ListViewHandle,
    fields of window: crate::lists::ViewRows {
        rows: BridgeAlbumsListRows = window.rows.rows,
        marked_rows: Vec<BridgeAlbumMarkedRow> = window.rows.marked_rows,
        groups: Vec<BridgeAlbumGridWindowGroup> =
            window.rows.groups.listed(window.start, window.group_start),
    }
}

#[uniffi::export]
impl AlbumsListViewSubscription {
    /// The cards whose rows the album grid follows: those of the albums whose
    /// details it shows and the card it keeps on top. Each value
    /// that answers for them says in `marked_rows` which of its rows each one
    /// is, in this order. The artist and composer lists mark no row.
    pub fn set_marked_cards(&self, cards: Vec<BridgeAlbumCard>) {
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
