//! A release's gallery as every platform's gallery pulls it.

use crate::types::BridgeError;

pulled_read! {
    /// A release's pictures grouped by source. The subscription keeps one
    /// live query open while the gallery is on screen, and `set_release`
    /// points it at another release. The subscription delivers nothing until
    /// `set_release` names a release.
    ReleaseGallerySubscription:
        bae_app::live_reads::LiveReleaseGallery => crate::types::BridgeReleaseGallerySnapshot,
    converted by crate::types::BridgeReleaseGallerySnapshot::from_core,
    built by release_gallery
}

#[uniffi::export]
impl ReleaseGallerySubscription {
    /// Read the gallery of `release_id` from now on; `None` reads nothing.
    pub fn set_release(&self, release_id: Option<String>) -> Result<(), BridgeError> {
        self.inner.set(release_id).map(|_revision| ()).map_err(BridgeError::from)
    }
}
