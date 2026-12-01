//! A release's gallery, grouped by source, as a live read on [`AppServices`].

use super::*;
use bae_views::ReleaseGallerySnapshot;

/// The gallery of the release the subscription is set to, as it changes:
/// each value answers the release and focus set last. Another release is a new
/// request on the same read.
pub fn subscribe_release_gallery(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> LiveReleaseGallery {
    follow_request(library, library_views.subscribe_release_gallery(None), |request, gallery| {
        ReleaseGallerySnapshot { request: request.clone(), gallery }
    })
}
