//! An import candidate's cover picker as the Mac pulls it.

use crate::types::{BridgeCoverGallery, BridgeError};

impl crate::types::BridgeCoverGallerySnapshot {
    fn from_core(snapshot: bae_import::CoverGallerySnapshot) -> Self {
        Self {
            candidate_key: snapshot.candidate.map(Into::into),
            gallery: snapshot.gallery.map(BridgeCoverGallery::from_core),
        }
    }
}

pulled_read! {
    /// The covers an import candidate's picker shows. The subscription keeps
    /// one live query while the picker is open, and `set_candidate` points it
    /// at another candidate. The subscription delivers nothing until
    /// `set_candidate` names a candidate.
    CoverGallerySubscription:
        bae_app::live_reads::LiveCoverGallery => crate::types::BridgeCoverGallerySnapshot,
    converted by crate::types::BridgeCoverGallerySnapshot::from_core,
    built by cover_gallery
}

#[uniffi::export]
impl CoverGallerySubscription {
    /// Read the picker of the candidate at `candidate_key` from now on; `None`
    /// reads nothing.
    pub fn set_candidate(&self, candidate_key: Option<Vec<u8>>) -> Result<(), BridgeError> {
        self.inner.set(candidate_key.map(Into::into)).map(|_revision| ()).map_err(BridgeError::from)
    }
}
