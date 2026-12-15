//! A release's gallery, grouped by source, as a live read on the album area.

use super::*;

/// The gallery of the release the subscription is set to, as it changes:
/// each value answers the release and focus set last. Another release is a new
/// request on the same read. A phone downloads no catalog pictures, so its
/// gallery has no catalog group; a desktop's has one for each catalog.
pub(crate) fn subscribe_release_gallery(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> LiveReleaseGallery {
    let query = crate::reads::release_gallery::subscribe_release_gallery(store, cfg!(desktop));
    LiveRead::new(library.until_closed(query), |_, snapshot| snapshot)
}
