//! The people area's list view, page and count subscriptions.

use crate::lists::{BridgePeopleListCount, BridgePeopleListRows};

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePeopleListView {
    pub start: u64,
    pub rows: BridgePeopleListRows,
}

pulled_read! {
    /// The rows around the positions the screen shows.
    PeopleListViewSubscription: crate::lists::ListViewHandle => BridgePeopleListView,
    converted by |value: bae_bridge_shared::lists::view::ListViewValue<BridgePeopleListRows>| BridgePeopleListView { start: value.start, rows: value.rows },
    built by list_view
}

#[uniffi::export]
impl PeopleListViewSubscription {
    pub fn set_visible(&self, first: u64, last: u64) {
        self.inner.set_visible(bae_bridge_shared::lists::view::Visible::new(first, last));
    }
}

pulled_read! {
    /// The rows of one page, read live.
    PeopleListPageSubscription: bae_store::live_query::LiveValues<BridgePeopleListRows> => BridgePeopleListRows,
    converted by std::convert::identity,
    built by list_page
}

pulled_read! {
    /// How many rows the list has and how many items they show.
    PeopleListCountSubscription: bae_store::live_query::LiveValues<BridgePeopleListCount> => BridgePeopleListCount,
    converted by std::convert::identity,
    built by list_count
}
