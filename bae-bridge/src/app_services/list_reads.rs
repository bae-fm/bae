//! Shared list handling and the lists library search exposes to media browsers.

use super::*;
use crate::lists::ListReads;
pub(super) use bae_bridge_shared::lists::reads::{list_position, list_reads, list_window};

impl AppServices {
    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen: the view runs as a task of the library's, and the screen holds
    /// the handle it returns. The view ends when the handle is cancelled or
    /// dropped, or the library closes; its handle then answers that it was
    /// cancelled. A library that has closed starts no view, and a view whose
    /// task panics ends, the panic reported as a bug.
    pub fn open_list_view(
        &self,
        reads: ListReads,
        visible: bae_bridge_shared::lists::view::Visible,
    ) -> crate::lists::ListViewHandle {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }

    /// One page of the albums library search's `query` lists; no query
    /// (`None`) lists none.
    pub fn subscribe_search_album_page(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            bae_bridge_search::reads::albums::subscribe_search_album_page(
                self.library.store(),
                query,
                page,
            )
            .process(|rows| Ok(crate::lists::ListRows::SearchAlbums(rows))),
        )
    }
    /// How many albums library search's `query` lists; no query (`None`)
    /// lists none.
    pub fn subscribe_search_album_count(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            bae_bridge_search::reads::albums::subscribe_search_album_count(
                self.library.store(),
                query,
            ),
        )
    }
}

/// How many rows a list has, as its first value at once, then one each
/// time a write moves it.
pub(super) fn list_rows(
    manager: &bae_app_base::LibraryManager,
    query: coven::LiveQuery<u64, bae_store::DbError>,
) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
    bae_bridge_shared::lists::reads::list_row_count(manager, query, |rows, items| {
        crate::lists::ListCount { rows, items, extra: crate::lists::ListCountExtra::None }
    })
}
