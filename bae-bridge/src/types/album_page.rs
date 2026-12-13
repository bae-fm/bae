//! What the album page's reads ask for, and where a track is in its track
//! list.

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

/// Where a track is in a release's track list: its group, and its place among
/// the group's tracks, each counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRevealedTrack {
    pub group_index: u32,
    pub track_index: u32,
    /// The track's place in a single list that also counts headings and side times.
    pub item_index: u32,
}
