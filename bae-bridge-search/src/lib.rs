//! The apps' live library search and the track a spoken request finds to play.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::{forward, OperationRuntime};

pub use screens::{BridgeLibrarySearchSnapshot, LibrarySearchSubscription};
pub use types::{BridgeSearchResults, BridgeSearchSectionCounts, BridgeTopPlayable};

mod screens;
mod types;

uniffi::setup_scaffolding!();

/// The apps' search calls for one open library.
#[derive(uniffi::Object)]
pub struct BridgeSearch {
    library: OpenLibrary,
    runtime: OperationRuntime,
}

impl BridgeSearch {
    /// Make the search object for a library on its runtime.
    pub fn new(library: OpenLibrary, runtime: OperationRuntime) -> Arc<Self> {
        Arc::new(Self { library, runtime })
    }
}

#[uniffi::export]
impl BridgeSearch {
    /// Open a live search that starts without a query.
    pub fn subscribe_library_search(&self) -> Arc<LibrarySearchSubscription> {
        let query = self.library.manager().until_closed(
            self.library.views().subscribe_library_search(None, bae_views::SEARCH_RESULT_LIMIT),
        );
        let search = bae_views::LiveLibrarySearch::new(query, |read, projection| {
            Some(bae_views::LibrarySearchSnapshot {
                query: read.request.clone(),
                results: bae_views::resolve_library_search_projection(projection),
                request_revision: read.revision,
            })
        });
        screens::library_search(search, self.runtime.clone())
    }
}

forward! { BridgeSearch: async this => {
    /// The track a spoken "play" of the search plays, read once, or `None`
    /// when the search finds no track to play.
    fn read_search_top_playable(query: String) -> Option<BridgeTopPlayable> {
        let Some(query) = bae_views::LibrarySearchQuery::parse(&query) else {
            return Ok(None);
        };
        Ok(this
            .library
            .views()
            .search_top_playable(&query)
            .await
            .map_err(bae_app_base::LibraryError::from)?
            .map(BridgeTopPlayable::from_core))
    }
}}

#[cfg(test)]
mod tests;
