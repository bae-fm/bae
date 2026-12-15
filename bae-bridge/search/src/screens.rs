//! The subscription a screen changes as the person types a query.

use bae_bridge_shared::{pulled_read, BridgeError};
use bae_views::LibrarySearchQuery;

use crate::BridgeSearchResults;

/// One value a live library search delivered.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibrarySearchSnapshot {
    /// The trimmed query these results answer; `None` when there is no search.
    pub query: Option<String>,
    pub results: BridgeSearchResults,
    /// The revision of the `set_query` call these results answer.
    pub request_revision: u64,
}

/// A live library search whose query changes in place: one reconfigurable
/// query for as long as the search field is open, instead of a new live query
/// per keystroke. A blank text is no search ([`LibrarySearchQuery::parse`]).
pub type LiveLibrarySearch =
    bae_store::live_query::LiveRead<Option<LibrarySearchQuery>, BridgeLibrarySearchSnapshot>;

pulled_read! {
    /// A live library search whose query changes in place as the person
    /// types: one query for as long as the search is open, not one per
    /// keystroke. It starts with no query.
    LibrarySearchSubscription: crate::LiveLibrarySearch => BridgeLibrarySearchSnapshot,
    converted by std::convert::identity,
    built by library_search
}

#[uniffi::export]
impl LibrarySearchSubscription {
    /// Search for `query`; `None`, or a blank one, is no search. Returns the
    /// revision the answer will carry.
    pub fn set_query(&self, query: Option<String>) -> Result<u64, BridgeError> {
        self.inner
            .set(query.as_deref().and_then(LibrarySearchQuery::parse))
            .map_err(BridgeError::from)
    }
}
