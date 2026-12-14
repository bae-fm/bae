use crate::lists::ListCount;

/// Which list a view or a count is of. A list is a value, not a type of its
/// own, because the bridge exports no generics.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeList {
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
