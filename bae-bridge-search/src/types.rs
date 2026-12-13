use bae_bridge_shared::{
    BridgeAlbumSearchResult, BridgeArtistSummary, BridgeComposerSummary, BridgeListedTrack,
    BridgeWorkSummary,
};
use bae_mirror::mirror_struct;

uniffi::use_remote_type!(bae_bridge_shared::BridgeArtistSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeComposerSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);
uniffi::use_remote_type!(bae_bridge_shared::BridgeWorkSummary);

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSearchResults {
    pub albums: Vec<BridgeAlbumSearchResult>,
    pub artists: Vec<BridgeArtistSummary>,
    pub tracks: Vec<BridgeListedTrack>,
    pub composers: Vec<BridgeComposerSummary>,
    pub works: Vec<BridgeWorkSummary>,
    /// Whether the search found anything of any kind, which the empty state
    /// reads.
    pub found: bool,
    /// How many rows each section lists; a section with none shows nothing.
    pub section_counts: BridgeSearchSectionCounts,
}

/// How many rows each section of a search's results lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSearchSectionCounts {
    pub albums: u64,
    pub artists: u64,
    pub tracks: u64,
    pub composers: u64,
    pub works: u64,
}

mirror_struct! {
    BridgeSearchSectionCounts = bae_views::SearchSectionCounts,
    from_core: fn,
    fields: { albums, artists, tracks, composers, works },
}

/// A track to play, with the release it is on.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTopPlayable {
    pub release_id: String,
    pub track_id: String,
}

impl BridgeSearchResults {
    pub(super) fn from_core(results: bae_views::album_detail::SearchResults) -> Self {
        let bae_views::album_detail::SearchResults {
            albums,
            artists,
            tracks,
            composers,
            works,
            found,
            section_counts,
        } = results;
        Self {
            albums: albums.into_iter().map(BridgeAlbumSearchResult::from_core).collect(),
            artists: artists.into_iter().map(BridgeArtistSummary::from_core).collect(),
            tracks: tracks.into_iter().map(BridgeListedTrack::from_core).collect(),
            composers: composers.into_iter().map(BridgeComposerSummary::from_core).collect(),
            works: works.into_iter().map(BridgeWorkSummary::from_core).collect(),
            found,
            section_counts: BridgeSearchSectionCounts::from_core(section_counts),
        }
    }
}

mirror_struct! {
    BridgeTopPlayable = bae_views::DbTopPlayable,
    from_core: pub(super) fn,
    fields: { release_id, track_id },
}
