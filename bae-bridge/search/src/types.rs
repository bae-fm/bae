use bae_bridge_shared::{
    remote_records, BridgeArtistSummary, BridgeComposerSummary, BridgeCreditLine, BridgeImageRef,
    BridgeListedTrack, BridgeTrackRow, BridgeWorkSummary,
};

uniffi::use_remote_type!(bae_bridge_shared::BridgeArtistSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeComposerSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeCreditLine);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);
uniffi::use_remote_type!(bae_bridge_shared::BridgeTrackRow);
uniffi::use_remote_type!(bae_bridge_shared::BridgeWorkSummary);

bae_bridge_search_records!(remote_records);

/// What a library search finds.
#[derive(Debug, Clone, Default, PartialEq, uniffi::Record)]
pub struct BridgeSearchResults {
    pub albums: Vec<BridgeAlbumSearchResult>,
    pub artists: Vec<BridgeArtistSummary>,
    pub tracks: Vec<BridgeTrackRow>,
    pub composers: Vec<BridgeComposerSummary>,
    pub works: Vec<BridgeWorkSummary>,
    /// Whether the search found anything of any kind, which the empty state
    /// reads.
    pub found: bool,
    /// How many rows each section lists; a section with none shows nothing.
    pub section_counts: BridgeSearchSectionCounts,
}

/// How many rows each section of a search's results lists.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSearchSectionCounts {
    pub albums: u64,
    pub artists: u64,
    pub tracks: u64,
    pub composers: u64,
    pub works: u64,
}
