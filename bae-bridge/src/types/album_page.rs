//! The album page's reads: what they ask for, and the album's head, release
//! choices and track list.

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

/// What the album page's release picker shows.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAlbumReleaseChoices {
    /// The album's releases in album order, the primary release first.
    pub releases: Vec<BridgeReleaseChoice>,
    /// The shown release's place in `releases`, which the release picker
    /// marks: the release that holds the requested track, else the one the
    /// request chose while the album holds it, else the primary release.
    pub shown_release_index: u32,
    /// Whether the shown release is not the primary release, so the page
    /// offers Set as primary release.
    pub shown_release_can_become_primary: bool,
    /// Whether the album has more than one release, so its page offers a
    /// choice between them.
    pub shows_release_choices: bool,
}

/// One release as the release picker lists it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseChoice {
    pub id: String,
    pub name: super::BridgeReleaseName,
}

/// The shown release's tracks as the album page draws them.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAlbumTrackList {
    /// The tracks by side, in playing order.
    pub track_groups: Vec<super::BridgeTrackGroup>,
    /// The place of the track the request named when the shown release holds
    /// it: the page opens at it; `None` opens the page at its top.
    pub revealed_track: Option<BridgeRevealedTrack>,
}

/// Where a track is in a release's track list: its group, and its place among
/// the group's tracks, each counted from 0.
#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct BridgeRevealedTrack {
    pub group_index: u32,
    pub track_index: u32,
}
