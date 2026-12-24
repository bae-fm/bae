//! A cover that a catalog offers for a release.

use super::*;

/// A cover a catalog offers, with what a picker says of it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeRemoteCover {
    pub image: BridgeRemoteImageSet,
    /// The service that serves the image ("Cover Art Archive", "Discogs"), a
    /// proper noun.
    pub source_name: String,
    pub label: BridgeCoverLabel,
}
