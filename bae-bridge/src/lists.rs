//! What a long list reads and delivers to its screen: the rows of a window or
//! page, by the list they belong to, the list's count, the position of a key,
//! and [`view`], which keeps a list's window around the rows on screen.

use bae_bridge_shared::lists::{values, view};

/// The reads, window and view handle of a list of these rows.
pub type ListReads = view::ListReads<ListRows>;
pub type ListWindowValue = values::ListWindowValue<ListRows>;
pub type LiveListWindow = values::LiveListWindow<ListRows>;
pub type ListViewHandle = view::ListViewHandle<ListRows>;

/// The rows of a list's window or page, by the list they belong to.
#[derive(Debug, Clone, PartialEq)]
pub enum ListRows {
    /// The tracks after the playing one, as the queue shows them.
    Upcoming(Vec<crate::types::BridgeQueueEntry>),
    /// The albums a library search lists, in title order.
    SearchAlbums(Vec<bae_views::album_detail::AlbumSearchResult>),
    /// History's plays, newest first.
    History(Vec<bae_views::history::HistoryRow>),
    /// The import list's items.
    #[cfg(desktop)]
    Import(Vec<bae_import::ImportListItem>),
}

/// One delivery of a list's count: how many rows it has, which sizes its
/// scroll view, and what changes with them.
#[derive(Debug, Clone, PartialEq)]
pub struct ListCount {
    pub rows: u64,
    /// How many distinct items the rows show: the album grid's albums, which
    /// grouped by artist show once under each of their artists, and the row
    /// count for every other list.
    pub items: u64,
    pub extra: ListCountExtra,
}

/// What a list's count carries beside its rows.
#[derive(Debug, Clone, PartialEq)]
pub enum ListCountExtra {
    None,
    /// History's menu of whose plays: the people it offers, and whose plays
    /// it shows.
    History {
        members: Vec<bae_views::history::HistoryMember>,
        shown: bae_views::history::HistoryShown,
    },
    /// The import list's count while filters narrow it: how many of its
    /// tab's entries the filters keep. The variant also holds the count of
    /// every tab.
    #[cfg(desktop)]
    Import {
        narrowed: Option<bae_import::NarrowedCount>,
        tabs: bae_import::TriageTabCounts,
    },
}

/// History's count as the list shows it: its plays, and its menu of whose
/// plays.
pub fn resolve_history_count(count: bae_views::history::HistoryCount) -> ListCount {
    ListCount {
        rows: count.plays,
        items: count.plays,
        extra: ListCountExtra::History { members: count.members, shown: count.shown },
    }
}
