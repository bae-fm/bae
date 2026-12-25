//! What a gallery draws beside its pictures: the sources they come in, and
//! the picture shown with its place among them.

use super::*;
use bae_types::gallery_shown::GalleryNeighbours;

/// The source a group of a gallery's pictures comes from, which the app
/// words.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeGalleryGroupKind {
    /// The release's saved cover, when no listed picture is it.
    Cover,
    /// The release's image files, or the folder's.
    ReleaseFiles,
    /// The pictures embedded in the audio's tags.
    Embedded,
    /// A catalog's pictures; `source_name` is the service's proper name
    /// (*Discogs*, *Cover Art Archive*). A phone downloads no catalog's
    /// pictures, so only a desktop has this group.
    #[cfg(desktop)]
    Catalog { source_name: String },
}

/// The pictures before and after the shown one, wrapping around the ends.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeGalleryNeighbours {
    pub previous: BridgeCoverKey,
    pub next: BridgeCoverKey,
}

impl BridgeGalleryNeighbours {
    pub fn from_core<Key>(
        neighbours: GalleryNeighbours<Key>,
        key: impl Fn(Key) -> BridgeCoverKey,
    ) -> Self {
        Self { previous: key(neighbours.previous), next: key(neighbours.next) }
    }
}
