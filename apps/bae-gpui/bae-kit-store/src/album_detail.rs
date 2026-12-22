use bae_gpui_bae_kit::{BridgeAlbumHead, BridgeAlbumReleaseChoices, BridgeAlbumTrackList};

// The bridge already gives these rows their display facts. Keep their records so
// the panes can format them using the current window's locale.
pub use bae_gpui_bae_kit::{
    BridgeRelease as ReleaseDetail, BridgeReleaseSummary as ReleaseSummary, BridgeTrack as Track,
    BridgeTrackGroup as TrackGroup,
};

/// The four answers for the album page's current request.
#[derive(Clone, Debug, PartialEq)]
pub struct AlbumDetail {
    pub head: BridgeAlbumHead,
    pub choices: BridgeAlbumReleaseChoices,
    pub release: ReleaseDetail,
    pub track_list: BridgeAlbumTrackList,
}
