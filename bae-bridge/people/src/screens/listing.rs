//! The list view of a person page's section with what the catalogs list.

use crate::types::BridgeListedItem;

list_view_subscription! {
    PersonListingViewSubscription => BridgePersonListingView,
    rows: Vec<BridgeListedItem> => Vec<BridgeListedItem>,
    converted by std::convert::identity
}
