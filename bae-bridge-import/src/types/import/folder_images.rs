//! A candidate's folder images as the Mac's lightbox reads them.

use super::super::BridgeFolderImages;
use bae_bridge_shared::BridgeMappingImage;

/// Which candidate's folder images a lightbox shows, and the file id of the
/// image the person moved to last.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFolderImagesRequest {
    pub candidate_key: Vec<u8>,
    pub focus: Option<String>,
}

/// The file ids of the images before and after the one a lightbox shows,
/// wrapping around the ends.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeFolderImageNeighbors {
    pub previous: String,
    pub next: String,
}

/// The image a lightbox shows, and the images before and after it, which a
/// lone image lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeFolderImageFocus {
    pub image: BridgeMappingImage,
    pub neighbors: Option<BridgeFolderImageNeighbors>,
}

/// One value the read delivered: the request it answered, and the images.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeFolderImagesSnapshot {
    pub request: Option<BridgeFolderImagesRequest>,
    pub images: Option<BridgeFolderImages>,
}
