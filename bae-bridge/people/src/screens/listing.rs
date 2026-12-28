//! The list view of a person page's section with what the catalogs list.

use crate::types::{BridgeListedItem, BridgeListedSectionEnd};

/// The rows of a window of a section's list, with where the person's page ends
/// the section.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ListingRows {
    pub items: Vec<BridgeListedItem>,
    pub end: BridgeListedSectionEnd,
}

bae_bridge_shared::list_view_subscription! {
    PersonListingViewSubscription => BridgePersonListingView,
    handle: bae_bridge_shared::lists::view::ListViewHandle<ListingRows>,
    fields of window: ListingRows {
        rows: Vec<BridgeListedItem> = window.rows.items,
        section_end: BridgeListedSectionEnd = window.rows.end,
    }
}
