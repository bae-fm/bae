//! A release's gallery as every platform's gallery pulls it.

use bae_bridge_shared::BridgeError;

pulled_read! {
    /// A release's pictures grouped by source. The subscription keeps one
    /// live query open while the gallery is on screen, and `set_release`
    /// points it at another release or picture. The subscription delivers nothing until
    /// `set_release` names a release.
    ReleaseGallerySubscription:
        crate::live_reads::LiveReleaseGallery => bae_bridge_shared::BridgeReleaseGallerySnapshot,
    converted by std::convert::identity,
    built by release_gallery
}

#[uniffi::export]
impl ReleaseGallerySubscription {
    /// Read the gallery of `release_id` from now on, shown on the picture
    /// `focus` names while the release has it; `None` reads nothing.
    pub fn set_release(
        &self,
        release_id: Option<String>,
        focus: Option<bae_bridge_shared::BridgeCoverKey>,
    ) -> Result<(), BridgeError> {
        let request = release_id
            .map(|release_id| bae_bridge_shared::BridgeReleaseGalleryRequest { release_id, focus });
        self.inner.set(request).map(|_revision| ()).map_err(BridgeError::from)
    }
}
