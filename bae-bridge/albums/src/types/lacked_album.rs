//! The page of an album the library lacks (§2.3, "A lacked album's page"): what the catalogs'
//! lists say of it, and once bae has read its release, that release's tracks and credits.

use super::BridgeCreditsSection;
use bae_bridge_shared::{BridgeCreditLine, BridgeDurationClock, BridgeLookupCatalog};

/// The page of an album the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedAlbum {
    pub title: String,
    pub year: Option<i32>,
    /// The address its catalog serves the cover from.
    pub cover_url: Option<String>,
    pub content: BridgeLackedAlbumContent,
}

/// What the page shows under its head.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeLackedAlbumContent {
    /// bae is reading the release. `credit` is the artists as the lists print them.
    Fetching { credit: Option<String> },
    /// The read of the release failed, or the device has no usable network.
    Unreachable { credit: Option<String>, catalog: BridgeLookupCatalog },
    /// bae keeps the release it read.
    Kept { album: BridgeKeptLackedAlbum },
}

/// What bae keeps of the release it read an album the library lacks from.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeKeptLackedAlbum {
    pub artist_line: BridgeCreditLine,
    /// The catalogs' links, in the order surfaces list catalogs.
    pub catalogs: Vec<bae_bridge_shared::BridgeReleaseRecord>,
    /// The page on Discogs with the data the page shows, which its Discogs data notice
    /// opens; `None` shows no notice.
    pub discogs_page: Option<url::Url>,
    /// The tracks in playing order.
    pub tracks: Vec<BridgeLackedTrack>,
    pub sections: Vec<BridgeCreditsSection>,
}

/// One track of an album the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedTrack {
    /// Which of the release's mediums it is on, from 0.
    pub medium: u32,
    /// The position its catalog prints.
    pub position: Option<String>,
    pub title: String,
    /// The track's artists, only where they differ from the album's.
    pub artist_line: Option<BridgeCreditLine>,
    pub duration: Option<BridgeDurationClock>,
}
