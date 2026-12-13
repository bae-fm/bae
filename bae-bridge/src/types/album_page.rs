//! What the album page reads, what its head shows, and where a track is
//! in its track list.

use super::{BridgeAlbum, BridgeAlbumRating};

/// The album with its linked credits and the ratings its header shows.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbumHead {
    pub album: BridgeAlbum,
    pub rating: BridgeAlbumRating,
}

/// What the album page reads: the album, the release the person chose on its
/// page, and the track the person opened the page at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct BridgeAlbumDetailRequest {
    pub album_id: String,
    /// The release the person chose on the album's page, or none to show the
    /// primary release.
    pub chosen_release_id: Option<String>,
    /// The track the person opened the page at, or none to open at its top.
    pub track_id: Option<String>,
}

impl BridgeAlbumDetailRequest {
    /// The album `album_id`, showing its primary release. Only tests build a
    /// request this way: the apps send the release the person chose.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn album(album_id: String) -> Self {
        BridgeAlbumDetailRequest { album_id, chosen_release_id: None, track_id: None }
    }
}
