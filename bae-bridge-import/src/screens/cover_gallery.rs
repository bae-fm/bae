//! An import candidate's cover picker as the Mac pulls it.

use crate::types::BridgeCoverGalleryRequest;
use bae_bridge_shared::BridgeError;

pulled_read! {
    /// The covers an import candidate's picker shows. The subscription keeps
    /// one live query while the picker is open, and `set_candidate` points it
    /// at another candidate or cover. The subscription delivers nothing until
    /// `set_candidate` names a candidate.
    CoverGallerySubscription:
        crate::live_reads::LiveCoverGallery => crate::types::BridgeCoverGallerySnapshot,
    converted by std::convert::identity,
    built by cover_gallery
}

#[uniffi::export]
impl CoverGallerySubscription {
    /// Read the picker of the candidate at `candidate_key` from now on, shown
    /// on the cover `focus` names while the picker has it; `None` reads
    /// nothing. The saved cover is a library release's, so no candidate's
    /// picker focuses it.
    pub fn set_candidate(
        &self,
        candidate_key: Option<Vec<u8>>,
        focus: Option<bae_bridge_shared::BridgeCoverKey>,
    ) -> Result<(), BridgeError> {
        if matches!(focus, Some(bae_bridge_shared::BridgeCoverKey::Saved)) {
            return Err(BridgeError::Diagnostic {
                category: bae_bridge_shared::BridgeErrorCategory::Internal,
                detail: "a candidate's picker has no saved cover to focus".to_string(),
            });
        }
        let request = candidate_key
            .map(|candidate_key| BridgeCoverGalleryRequest { candidate_key, focus });
        self.inner.set(request).map(|_revision| ()).map_err(BridgeError::from)
    }
}
