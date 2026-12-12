//! What the album page's reads ask for, its head, and where a track is in its
//! track list.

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

impl From<BridgeAlbumDetailRequest> for bae_views::album_detail::AlbumDetailRequest {
    fn from(
        BridgeAlbumDetailRequest { album_id, chosen_release_id, track_id }: BridgeAlbumDetailRequest,
    ) -> Self {
        Self { album_id, chosen_release_id, track_id }
    }
}

impl From<bae_views::album_detail::AlbumDetailRequest> for BridgeAlbumDetailRequest {
    fn from(request: bae_views::album_detail::AlbumDetailRequest) -> Self {
        let bae_views::album_detail::AlbumDetailRequest { album_id, chosen_release_id, track_id } =
            request;
        Self { album_id, chosen_release_id, track_id }
    }
}

/// What the album page's head shows: the album and how its ratings show.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAlbumHead {
    pub album: super::BridgeAlbum,
    /// Who rated the album, and whether this person can.
    pub rating: super::BridgeAlbumRating,
}

/// Where a track is in a release's track list: its group, and its place among
/// the group's tracks, each counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRevealedTrack {
    pub group_index: u32,
    pub track_index: u32,
}
