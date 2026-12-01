//! What a gallery draws beside its pictures: the sources they come in, and
//! the picture shown with its place among them.

use super::*;

/// The source a group of a gallery's pictures comes from, which the app
/// words.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeGalleryGroupKind {
    /// The release's saved cover, when no listed picture is it.
    Cover,
    /// The release's image files, or the folder's.
    ReleaseFiles,
    /// The pictures embedded in the audio's tags.
    Embedded,
    /// A catalog's pictures; `source_name` is the service's proper name
    /// (*Discogs*, *Cover Art Archive*).
    Catalog { source_name: String },
}

/// The pictures before and after the shown one, wrapping around the ends.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeGalleryNeighbours {
    pub previous: BridgeCoverKey,
    pub next: BridgeCoverKey,
}

/// The picture a gallery shows: its key, its place among all the gallery's
/// pictures counted from zero, how many pictures there are, and the pictures
/// around it. A lone picture has no neighbours.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeGalleryShown {
    pub key: BridgeCoverKey,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<BridgeGalleryNeighbours>,
}

impl BridgeGalleryShown {
    /// The shown picture of core's gallery, its keys named by `key`.
    pub(crate) fn from_core<Key>(
        shown: bae_types::gallery_shown::GalleryShown<Key>,
        key: impl Fn(Key) -> BridgeCoverKey,
    ) -> Self {
        Self {
            key: key(shown.key),
            position: shown.position,
            total: shown.total,
            neighbours: shown.neighbours.map(|around| BridgeGalleryNeighbours {
                previous: key(around.previous),
                next: key(around.next),
            }),
        }
    }
}
