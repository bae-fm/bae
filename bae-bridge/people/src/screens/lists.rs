//! The people area's list view, page and count subscriptions.

use crate::lists::{BridgePeopleListCount, BridgePeopleListRows};

list_view_subscription! {
    PeopleListViewSubscription => BridgePeopleListView,
    rows: BridgePeopleListRows => BridgePeopleListRows,
    converted by std::convert::identity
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
