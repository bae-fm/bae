//! How the area's lists' reads are built.

use super::*;
use crate::lists::{ListReads, ListViewHandle};
pub(super) use bae_bridge_shared::lists::reads::{list_position, list_reads, list_window};

impl TransfersServices {
    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen: the view runs as a task of the library's, and the screen holds
    /// the handle it returns. The view ends when the handle is cancelled or
    /// dropped, or the library closes.
    pub fn open_list_view(
        &self,
        reads: ListReads,
        visible: bae_bridge_shared::lists::view::Visible,
    ) -> ListViewHandle {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }
}

/// How many rows a list has, as its first value at once, then one each time a
/// write moves it.
pub(super) fn list_rows(
    manager: &bae_app_base::LibraryManager,
    query: coven::LiveQuery<u64, bae_store::DbError>,
) -> bae_store::live_query::LiveValues<crate::lists::BridgeTransfersListCount> {
    bae_bridge_shared::lists::reads::list_row_count(manager, query, |rows, items| {
        crate::lists::BridgeTransfersListCount {
            rows,
            items,
            extra: crate::lists::BridgeTransfersListCountExtra::None,
        }
    })
}
