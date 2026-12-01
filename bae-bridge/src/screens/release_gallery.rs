//! A release's gallery as every platform's gallery pulls it.

use crate::types::BridgeError;

pulled_read! {
    /// A release's pictures grouped by source. The subscription keeps one
    /// live query open while the gallery is on screen, and `set_release`
    /// points it at another release or picture. The subscription delivers nothing until
    /// `set_release` names a release.
    ReleaseGallerySubscription:
        bae_app::live_reads::LiveReleaseGallery => crate::types::BridgeReleaseGallerySnapshot,
    converted by crate::types::BridgeReleaseGallerySnapshot::from_core,
    built by release_gallery
}

#[uniffi::export]
impl ReleaseGallerySubscription {
    /// Read the gallery of `release_id` from now on, shown on the picture
    /// `focus` names while the release has it; `None` reads nothing. A device
    /// that downloads no catalog pictures, as a phone, passes false for
    /// `downloads_catalogs` and gets no catalog group.
    pub fn set_release(
        &self,
        release_id: Option<String>,
        focus: Option<crate::types::BridgeCoverKey>,
        downloads_catalogs: bool,
    ) -> Result<(), BridgeError> {
        let request = release_id.map(|release_id| bae_views::ReleaseGalleryRequest {
            release_id,
            focus: focus.map(crate::types::BridgeCoverKey::into_picture),
            downloads_catalogs,
        });
        self.inner.set(request).map(|_revision| ()).map_err(BridgeError::from)
    }
}
