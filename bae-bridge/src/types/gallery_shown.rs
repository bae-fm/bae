//! What a gallery draws beside its pictures: the sources they come in, and
//! the picture shown with its place among them.

use super::*;
use bae_types::gallery_shown::{GalleryGroupKind, GalleryNeighbours};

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

impl BridgeGalleryGroupKind {
    /// The kind of a group of core's. A phone downloads no catalog picture, so
    /// core sends it no catalog group: one that arrives is a bug, which the
    /// bridge's runtime reports and answers as an internal error.
    pub(crate) fn from_core(kind: GalleryGroupKind) -> Self {
        match kind {
            GalleryGroupKind::Cover => Self::Cover,
            GalleryGroupKind::ReleaseFiles => Self::ReleaseFiles,
            GalleryGroupKind::Embedded => Self::Embedded,
            #[cfg(desktop)]
            GalleryGroupKind::Catalog { source_name } => Self::Catalog { source_name },
            #[cfg(not(desktop))]
            GalleryGroupKind::Catalog { .. } => {
                unreachable!("core sends a phone's gallery no catalog group")
            }
        }
    }
}

/// The pictures before and after the shown one, wrapping around the ends.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeGalleryNeighbours {
    pub previous: BridgeCoverKey,
    pub next: BridgeCoverKey,
}

impl BridgeGalleryNeighbours {
    pub(crate) fn from_core<Key>(
        neighbours: GalleryNeighbours<Key>,
        key: impl Fn(Key) -> BridgeCoverKey,
    ) -> Self {
        Self { previous: key(neighbours.previous), next: key(neighbours.next) }
    }
}
