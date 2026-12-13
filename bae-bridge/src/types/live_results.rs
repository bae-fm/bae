use crate::lists::ListCount;

/// Which list a view or a count is of. A list is a value, not a type of its
/// own, because the bridge exports no generics.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeList {
    /// The album grid under `sort`, flat or grouped by artist.
    AlbumGrid { sort: Vec<crate::types::BridgeSortCriterion>, group_by_artist: bool },
    /// The artist list under `sort`.
    Artists { sort: Vec<crate::types::BridgeArtistSortCriterion> },
    /// The composer list under `sort`.
    Composers { sort: Vec<crate::types::BridgeComposerSortCriterion> },
    /// The download queue, in the order queued.
    Downloads,
    /// The context's tracks after the playing one, in the context lane's
    /// position order, or in its shuffled order when `shuffled` is true.
    Upcoming { shuffled: bool },
    /// The Storage Manager's releases under `sort` and `filter`, narrowed by
    /// the library search `search` finds when it is not blank.
    Storage {
        sort: crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: String,
    },
    /// The phones' Releases page's releases under `filter`, by album title.
    PhoneReleases { filter: crate::BridgePhoneReleaseFilter },
    /// History's plays, newest first: everyone's, or the plays of the person
    /// whose member id `member` names.
    History { member: Option<String> },
}

/// Which list a media browser reads a page or the count of: the lists it
/// shows a page at a time.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePagedList {
    /// The flat album grid under `sort`.
    AlbumGrid { sort: Vec<crate::types::BridgeSortCriterion> },
    /// The composer list under `sort`.
    Composers { sort: Vec<crate::types::BridgeComposerSortCriterion> },
    /// An album's tracks: its main release's, in playing order.
    AlbumTracks { album_id: String },
    /// The albums library search lists for `query`: the first it finds, up
    /// to library search's result limit (`SEARCH_RESULT_LIMIT`), in title
    /// order. A blank query lists none.
    SearchAlbums { query: String },
}

/// The list's counts and the values the screen shows beside them.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeListCount {
    /// The row count sizes the scroll view.
    pub rows: u64,
    /// The number of distinct items. The album grid can list an album
    /// under several artists.
    pub items: u64,
    pub extra: BridgeListCountExtra,
}

impl From<ListCount> for BridgeListCount {
    fn from(count: ListCount) -> Self {
        Self {
            rows: count.rows,
            items: count.items,
            extra: BridgeListCountExtra::from_core(count.extra),
        }
    }
}

/// The rows of a window or a page, by the list they belong to.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeListRows {
    Albums {
        rows: Vec<crate::types::BridgeAlbumAppearance>,
    },
    Artists {
        rows: Vec<crate::types::BridgeArtistSummary>,
    },
    Composers {
        rows: Vec<crate::types::BridgeComposerSummary>,
    },
    Downloads {
        rows: Vec<crate::types::BridgeDownloadOp>,
    },
    Upcoming {
        rows: Vec<crate::types::BridgeQueueEntry>,
    },
    PhoneReleases {
        rows: Vec<crate::BridgePhoneReleaseRow>,
    },
    Storage {
        rows: Vec<crate::types::BridgeStorageRow>,
    },
    AlbumTracks {
        rows: Vec<crate::types::BridgeListedTrack>,
    },
    SearchAlbums {
        rows: Vec<crate::types::BridgeAlbumSearchResult>,
    },
    History {
        rows: Vec<crate::types::BridgeHistoryPlay>,
    },
    /// The import list's items.
    #[cfg(desktop)]
    Import {
        items: Vec<crate::types::BridgeImportListItem>,
    },
}

/// What a list's count carries beside its rows.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeListCountExtra {
    None,
    AlbumGrid {
        /// Whether the library holds at least one track, so Shuffle Library
        /// has something to play.
        can_shuffle: bool,
        /// Whether the grid groups its rows by artist, so the grid lays them
        /// out from the read that counts them.
        grouped: bool,
        /// Whether every card of the grid shows an artist line, as the flat
        /// grid's do; the grid grouped by artist names the cards that do in
        /// its sections' `artist_lines`.
        every_card_shows_artist_line: bool,
    },
    /// The Storage Manager's total size of its releases' files, and whether
    /// a search narrows the list.
    Storage {
        total_size: u64,
        searching: bool,
    },
    /// History's menu of whose plays: the people it offers, this device's
    /// person first and the others by name, and whose plays it shows.
    History {
        members: Vec<super::BridgeHistoryMember>,
        shown: super::BridgeHistoryShown,
    },
    /// How many of the import list's tab entries its filters keep, while
    /// they narrow it, and every tab's count, which the tab bar shows.
    #[cfg(desktop)]
    Import {
        narrowed: Option<bae_bridge_shared::BridgeNarrowedCount>,
        tabs: crate::types::BridgeTriageTabCounts,
    },
}
