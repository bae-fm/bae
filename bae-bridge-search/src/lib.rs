//! The apps' live library search and the track a spoken request finds to play.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::{forward, OperationRuntime};

uniffi::setup_scaffolding!();

// The macro `bae_bridge_search_records`, which declares for uniffi each record
// that this crate's reads generate.
coven::records!();

pub mod reads;
mod screens;
mod types;

pub use screens::{BridgeLibrarySearchSnapshot, LibrarySearchSubscription, LiveLibrarySearch};
pub use types::*;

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
        let query = self.library.manager().until_closed(reads::results::subscribe_library_search(
            self.library.store(),
            bae_views::SEARCH_RESULT_LIMIT,
        ));
        let search = LiveLibrarySearch::new(query, |read, results| {
            Some(BridgeLibrarySearchSnapshot {
                query: read.request.as_ref().map(|query| query.as_str().to_string()),
                results,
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
        Ok(reads::results::top_playable(this.library.store(), &query)
            .await
            .map_err(bae_app_base::LibraryError::from)?)
    }
}}

#[cfg(test)]
mod tests;
