//! The live read of the library albums that a text finds, which an album picker follows.

use std::{rc::Rc, sync::Arc};

use bae_bridge::BridgeListRows;
use bae_gpui_bae_kit::{BridgeAlbumSearchResult, BugReporter};
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};

use crate::{
    bridge_list_queries::checked_values,
    list_answers::{own_answer, search_albums},
};

/// Opens the live read of the albums a text finds.
pub type AlbumSearchOpener = Rc<dyn Fn(String) -> Arc<PulledValues<Vec<BridgeAlbumSearchResult>>>>;

/// The albums of each page that `page` pulls for an album search.
pub fn album_search_rows(
    page: Arc<PulledValues<BridgeListRows>>,
    reporter: Arc<dyn BugReporter>,
) -> Arc<PulledValues<Vec<BridgeAlbumSearchResult>>> {
    checked_values!(page, move |rows| {
        own_answer(search_albums(rows), "Read the album search", reporter.as_ref())
    })
}
