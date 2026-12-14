//! The transfers area's list view and count subscriptions.

use crate::lists::{BridgeTransfersListCount, BridgeTransfersListRows};

list_view_subscription! {
    TransfersListViewSubscription => BridgeTransfersListView,
    rows: BridgeTransfersListRows => BridgeTransfersListRows,
    converted by std::convert::identity
}

pulled_read! {
    /// How many releases or entries the list has, and what changes with them.
    TransfersListCountSubscription: bae_store::live_query::LiveValues<BridgeTransfersListCount> => BridgeTransfersListCount,
    converted by std::convert::identity,
    built by list_count
}
