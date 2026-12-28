//! The page of an album the library lacks (§2.3, "A lacked album's page"): what the catalogs'
//! lists say of it, and once bae has read its release, that release's tracks and credits.

use super::BridgeCreditsSection;
use bae_bridge_shared::{
    BridgeCreditLine, BridgeDurationClock, BridgeLackedFailure, BridgeSideHeading,
};

/// The page of an album the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedAlbum {
    pub title: String,
    pub year: Option<i32>,
    /// The address its catalog serves the cover from.
    pub cover_url: Option<String>,
    /// The catalogs' links, in the order surfaces list catalogs: the release's once bae
    /// keeps it, and until then the one of the catalog that lists the album.
    pub catalogs: Vec<bae_bridge_shared::BridgeReleaseRecord>,
    /// The album the library has gained of this one since the page opened it as lacked;
    /// `None` while the library lacks it.
    pub held_album_id: Option<String>,
    pub content: BridgeLackedAlbumContent,
}

/// What the page shows under its head.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeLackedAlbumContent {
    /// bae is reading the release. `credit` is the artists as the lists print them.
    Fetching { credit: Option<String> },
    /// The release could not be read, or the device has no usable network. `catalog` is
    /// the name of the catalog that failed, the same in every language.
    Unread { credit: Option<String>, catalog: String, failure: BridgeLackedFailure },
    /// bae keeps the release it read.
    Kept { album: BridgeKeptLackedAlbum },
}

/// What bae keeps of the release it read an album the library lacks from.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeKeptLackedAlbum {
    pub artist_line: BridgeCreditLine,
    /// The page on Discogs with the data the page shows, which its Discogs data notice
    /// opens; `None` shows no notice.
    pub discogs_page: Option<url::Url>,
    /// The tracks in playing order, one group for each of the release's mediums.
    pub track_groups: Vec<BridgeLackedTrackGroup>,
    pub sections: Vec<BridgeCreditsSection>,
}

/// The tracks of one medium of an album the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedTrackGroup {
    /// The disc that heads the group, on a release of more than one medium.
    pub heading: Option<BridgeSideHeading>,
    pub tracks: Vec<BridgeLackedTrack>,
    /// The index in `tracks` of the first track in the second column, or none when one
    /// column has every track.
    pub second_column_start: Option<u32>,
}

/// One track of an album the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedTrack {
    /// The position its catalog prints, else its number on its medium.
    pub position: String,
    pub title: String,
    /// The track's artists, only where they differ from the album's.
    pub artist_line: Option<BridgeCreditLine>,
    pub duration: Option<BridgeDurationClock>,
}
