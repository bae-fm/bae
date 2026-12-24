use std::mem::{discriminant, Discriminant};

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeGallerySource, BridgeImageRef, BridgeLibraryImageType, PictureFit,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageContent {
    Picture(BridgeCoverImageSource),
    Avatar { member: String, version: String },
}

impl From<BridgeCoverImageSource> for ImageContent {
    fn from(source: BridgeCoverImageSource) -> Self {
        Self::Picture(source)
    }
}

impl ImageContent {
    pub fn tiled_source(&self) -> Option<&BridgeCoverImageSource> {
        match self {
            Self::Avatar { .. } => None,
            Self::Picture(BridgeCoverImageSource::Library { image })
                if image.image_type != BridgeLibraryImageType::Cover =>
            {
                None
            }
            Self::Picture(source) => Some(source),
        }
    }

    pub(super) fn key(&self, pixels: u32, fit: PictureFit) -> ImageKey {
        use BridgeCoverImageSource::*;
        let source = match self {
            Self::Picture(Library { image })
            | Self::Picture(ReleaseImage {
                source: BridgeGallerySource::Cover { image }, ..
            }) => SourceToken::library(image),
            Self::Picture(ReleaseImage {
                source: BridgeGallerySource::ReleaseFile { file_id },
                ..
            }) => SourceToken::ReleaseFile(file_id.clone()),
            Self::Picture(ReleaseImage {
                source: BridgeGallerySource::EmbeddedPicture { picture_id },
                ..
            }) => SourceToken::EmbeddedPicture(picture_id.clone()),
            Self::Picture(Remote { image }) => SourceToken::Remote(image.url.clone()),
            Self::Picture(Local { file }) => SourceToken::Local {
                path: file.path.clone(),
                modified_at_ns: file.modified_at_ns,
                size: file.size,
            },
            Self::Picture(Embedded { hash, .. }) => SourceToken::EmbeddedCover(hash.clone()),
            Self::Avatar { member, version } => {
                SourceToken::Avatar(member.clone(), version.clone())
            }
        };
        ImageKey { source, pixels, fit }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct ImageKey {
    source: SourceToken,
    pub(super) pixels: u32,
    fit: PictureFit,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SourceToken {
    Library { kind: Discriminant<BridgeLibraryImageType>, id: String, version: String },
    ReleaseFile(String),
    EmbeddedPicture(String),
    Remote(String),
    Local { path: Vec<u8>, modified_at_ns: i64, size: u64 },
    EmbeddedCover(String),
    Avatar(String, String),
}

impl SourceToken {
    fn library(image: &BridgeImageRef) -> Self {
        Self::Library {
            kind: discriminant(&image.image_type),
            id: image.id.clone(),
            version: image.version.clone(),
        }
    }
}
