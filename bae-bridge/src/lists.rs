//! What a long list reads and delivers to its screen: the rows of a window or
//! page, by the list they belong to, the list's count, the position of a key,
//! and [`view`], which keeps a list's window around the rows on screen.

use bae_bridge_shared::lists::{values, view};
use bae_store::WindowRead;

/// The reads, window, count and view handle of a list of these rows.
pub type ListReads = view::ListReads<ListRows>;
pub type ListWindowValue = values::ListWindowValue<ListRows>;
pub type LiveListWindow = values::LiveListWindow<ListRows>;
pub type ListCount = values::ListCount<ListCountExtra>;
pub type ListViewHandle = view::ListViewHandle<ListRows>;

/// The rows of a list's window or page, by the list they belong to.
#[derive(Debug, Clone, PartialEq)]
pub enum ListRows {
    /// The album grid's rows, and an artist's page's albums, each an album
    /// appearance.
    Albums(Vec<crate::types::BridgeAlbumAppearance>),
    /// The artist list's rows.
    Artists(Vec<crate::types::BridgeArtistSummary>),
    /// The composer list's rows.
    Composers(Vec<crate::types::BridgeComposerSummary>),
    /// A composer's page's rows: its works, then its unlinked credits.
    ComposerPage(Vec<crate::types::BridgeComposerDetailRow>),
    /// The *Works* section of a person's page: its works, each with the
    /// parts beneath it.
    PersonWorks(Vec<crate::types::BridgePersonWork>),
    /// A membership section of a person's page: the members of a band, or
    /// the bands of a member.
    PersonMembers(Vec<crate::types::BridgePersonMember>),
    /// The download queue's entries, each with its release.
    Downloads(Vec<crate::types::BridgeDownloadOp>),
    /// The tracks after the playing one, as the queue shows them.
    Upcoming(Vec<bae_playback::QueueItem>),
    /// The artists an artist picker's text finds.
    ArtistSearch(Vec<crate::types::BridgeArtistSearchResult>),
    /// The people a merge's finder finds, each with the sections of their
    /// page.
    PersonMerge(Vec<crate::types::BridgeMergeCandidate>),
    /// The Storage Manager's rows, each a release beside its album.
    Storage(Vec<crate::types::BridgeStorageRow>),
    /// The phones' Releases page's rows.
    PhoneReleases(Vec<crate::types::BridgePhoneReleaseRow>),
    /// An album's tracks as a media browser lists them: its main release's.
    AlbumTracks(Vec<bae_members::profiles::ListedTrack>),
    /// A work's children as a media browser lists them: its parts, then the
    /// releases that perform it.
    WorkChildren(Vec<crate::types::BridgeWorkChild>),
    /// The albums a library search lists, in title order.
    SearchAlbums(Vec<bae_views::album_detail::AlbumSearchResult>),
    /// History's plays, newest first.
    History(Vec<bae_views::history::HistoryRow>),
    /// The import list's items.
    #[cfg(desktop)]
    Import(Vec<bae_import::ImportListItem>),
}

/// What a list's count carries beside its rows.
#[derive(Debug, Clone, PartialEq)]
pub enum ListCountExtra {
    None,
    /// Whether the library holds at least one track, so the album grid's
    /// Shuffle has something to play, whether the grid groups its rows by
    /// artist, and whether every card shows an artist line.
    AlbumGrid {
        can_shuffle: bool,
        grouped: bool,
        every_card_shows_artist_line: bool,
    },
    /// The Storage Manager's total size of its releases' files, and whether
    /// a search narrows the list.
    Storage {
        total_size: u64,
        searching: bool,
    },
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

/// One delivery of an artist search window: the artists it holds.
pub fn resolve_artist_search_window(
    read: WindowRead<crate::types::BridgeMergeCandidate>,
) -> ListWindowValue {
    ListWindowValue::of(read, |rows| {
        ListRows::ArtistSearch(rows.into_iter().map(|row| row.found).collect())
    })
}

/// One delivery of the merge finder's window: the people it holds, each with
/// the sections of their page.
pub fn resolve_person_merge_window(
    read: WindowRead<crate::types::BridgeMergeCandidate>,
) -> ListWindowValue {
    ListWindowValue::of(read, ListRows::PersonMerge)
}

/// The Storage Manager list's count as the list shows it: its releases, their
/// files' total size, and whether a search narrows it.
pub(crate) fn resolve_storage_count(
    counts: crate::reads::storage_list::StorageCounts,
) -> ListCount {
    ListCount {
        rows: counts.rows,
        items: counts.rows,
        extra: ListCountExtra::Storage {
            total_size: counts.total_size,
            searching: counts.searching,
        },
    }
}

/// One delivery of a Storage Manager window as the list shows it.
pub fn resolve_storage_window(read: WindowRead<crate::types::BridgeStorageRow>) -> ListWindowValue {
    ListWindowValue::of(read, ListRows::Storage)
}

/// The phones' list's count as the list shows it: its releases and their
/// files' total size.
pub(crate) fn resolve_phone_release_count(
    counts: crate::reads::phone_releases::PhoneReleaseCounts,
) -> ListCount {
    ListCount {
        rows: counts.releases,
        items: counts.releases,
        extra: ListCountExtra::Storage { total_size: counts.total_size, searching: false },
    }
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

#[cfg(test)]
#[path = "lists/view_tests.rs"]
mod view_tests;
