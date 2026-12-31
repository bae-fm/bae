//! The pictures of a person as the lightbox over their page shows them: the
//! kept ones, then each source's.

use super::BridgeFetchedSource;
use bae_bridge_shared::BridgeImageRef;

/// Where the bytes of a picture of a person's lightbox come from.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonGalleryImage {
    /// bae's own copy.
    Kept { image: BridgeImageRef },
    /// The address `source` shows the picture at.
    Source { source: BridgeFetchedSource, url: String },
}

/// The pictures before and after one of a person's lightbox, by their ids,
/// wrapping around the ends.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonGalleryNeighbours {
    pub previous: String,
    pub next: String,
}

/// One picture of a person's lightbox.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonGalleryPicture {
    /// What tells the picture from the lightbox's others: a kept picture's
    /// id, or the address a source shows it at.
    pub id: String,
    pub image: BridgePersonGalleryImage,
    /// The page of the person's Discogs record, which Discogs' data notice
    /// under a picture from Discogs opens; none for another picture.
    pub discogs_page: Option<url::Url>,
    /// None for a lone picture.
    pub neighbours: Option<BridgePersonGalleryNeighbours>,
}

/// The pictures from one place, in the strip under that place's name.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonGalleryGroup {
    /// The person's kept pictures.
    Library { pictures: Vec<BridgePersonGalleryPicture> },
    /// The pictures a source shows, which the library doesn't keep.
    Source { source: BridgeFetchedSource, pictures: Vec<BridgePersonGalleryPicture> },
    /// A source that is still asked, whose name shows with a spinner.
    Waiting { source: BridgeFetchedSource },
}

impl BridgePersonGalleryGroup {
    pub fn pictures(&self) -> &[BridgePersonGalleryPicture] {
        match self {
            Self::Library { pictures } | Self::Source { pictures, .. } => pictures,
            Self::Waiting { .. } => &[],
        }
    }

    pub fn pictures_mut(&mut self) -> &mut [BridgePersonGalleryPicture] {
        match self {
            Self::Library { pictures } | Self::Source { pictures, .. } => pictures,
            Self::Waiting { .. } => &mut [],
        }
    }
}

/// What the lightbox over a person's page shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonGallery {
    /// The person has a picture to show.
    Pictures {
        /// The kept pictures, then the sources in the order the pictures
        /// screen lists them. A source that gave no other picture than the
        /// kept ones has no group.
        groups: Vec<BridgePersonGalleryGroup>,
        /// The picture of `groups` the lightbox opens on: the main picture,
        /// else the first.
        opens_on: BridgePersonGalleryPicture,
        shows_strip: bool,
        /// Whether the lightbox keeps the line of Discogs' data notice under
        /// each picture, as it does when one is from Discogs.
        keeps_discogs_line: bool,
    },
    /// No picture yet, and a source is still asked.
    Waiting,
    /// No picture, and bae could not reach these sources.
    Unreachable { sources: Vec<BridgeFetchedSource> },
    /// No picture, and Discogs is not asked without a stored key.
    DiscogsNeedsKey,
    /// Neither the library nor a source has a picture of the person.
    NoPictures,
}
