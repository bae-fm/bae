//! What a long list reads and delivers to its screen: the rows of a window or
//! page, by the list they belong to, the list's count, the position of a key,
//! and [`view`], which keeps a list's window around the rows on screen.

pub mod view;

use bae_store::list_windows::OrderKey;
use bae_store::live_query::LiveRead;
use bae_store::{ListWindow, WindowRead};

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
    ComposerPage(Vec<bae_views::album_detail::ComposerDetailRow>),
    /// The *Works* section of a person's page: its works, each with the
    /// parts beneath it.
    PersonWorks(Vec<bae_views::person_page::PersonWork>),
    /// A membership section of a person's page: the members of a band, or
    /// the bands of a member.
    PersonMembers(Vec<bae_views::person_members::PersonMember>),
    /// The download queue's entries, each with its release.
    Downloads(Vec<bae_transfers::DownloadRow>),
    /// The tracks after the playing one, as the queue shows them.
    Upcoming(Vec<bae_playback::QueueItem>),
    /// The artists an artist picker's text finds.
    ArtistSearch(Vec<bae_views::album_detail::ArtistSearchResult>),
    /// The people a merge's finder finds, each with the sections of their
    /// page.
    PersonMerge(Vec<bae_views::person_merge::MergeCandidate>),
    /// The Storage Manager's rows, each a release beside its album.
    Storage(Vec<bae_views::album_detail::StorageRow>),
    /// The phones' Releases page's rows.
    PhoneReleases(Vec<bae_views::phone_releases::PhoneReleaseRow>),
    /// An album's tracks as a media browser lists them: its main release's.
    AlbumTracks(Vec<bae_members::profiles::ListedTrack>),
    /// A work's children as a media browser lists them: its parts, then the
    /// releases that perform it.
    WorkChildren(Vec<bae_views::album_detail::WorkChild>),
    /// The albums a library search lists, in title order.
    SearchAlbums(Vec<bae_views::album_detail::AlbumSearchResult>),
    /// History's plays, newest first.
    History(Vec<bae_views::history::HistoryRow>),
    /// The import list's items.
    #[cfg(desktop)]
    Import(Vec<bae_import::ImportListItem>),
}

/// One delivery of a list's window: the request it answers, its rows, and
/// each row's key, in the same order.
#[derive(Debug, Clone)]
pub struct ListWindowValue {
    pub window: ListWindow,
    pub rows: ListRows,
    pub keys: Vec<OrderKey>,
}

impl ListWindowValue {
    /// Build the value from `read`, with its rows in the [`ListRows`] variant
    /// that `rows` returns.
    pub fn of<R>(read: WindowRead<R>, rows: impl FnOnce(Vec<R>) -> ListRows) -> Self {
        let WindowRead { window, rows: keyed } = read;
        let (read_rows, keys) = keyed.into_iter().unzip();
        Self { window, rows: rows(read_rows), keys }
    }
}

/// A window of a list read live: the list's view moves the window on the
/// same live query, and each read answers the window last set.
pub type LiveListWindow = LiveRead<ListWindow, ListWindowValue>;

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

/// Where a key sits in a list: how many rows come before it.
#[derive(Debug, Clone, PartialEq)]
pub struct ListPosition {
    pub key: OrderKey,
    pub rows_before: u64,
}

/// The position of a key read live: the caller changes the key on the same
/// live query, and each read answers the key last set.
pub type LiveListPosition = LiveRead<OrderKey, ListPosition>;

/// One delivery of a window of an album section of a person's page.
pub fn resolve_album_window(read: WindowRead<bae_views::DbAlbumAppearance>) -> ListWindowValue {
    ListWindowValue::of(read, album_rows)
}

fn album_rows(rows: Vec<bae_views::DbAlbumAppearance>) -> ListRows {
    ListRows::Albums(
        rows.into_iter()
            .map(bae_views::album_detail::AlbumAppearance::from_raw)
            .map(crate::types::BridgeAlbumAppearance::from_core)
            .collect(),
    )
}

/// One delivery of a composer's page's window as the page shows it.
pub fn resolve_composer_detail_window(
    read: WindowRead<bae_views::DbComposerDetailRow>,
) -> ListWindowValue {
    ListWindowValue::of(read, |rows| {
        ListRows::ComposerPage(
            rows.into_iter().map(bae_views::composer_detail::composer_detail_row_of).collect(),
        )
    })
}

/// One delivery of an artist search window: the artists it holds, each beside
/// its image and its other names.
pub fn resolve_artist_search_window(
    read: WindowRead<bae_views::DbArtistSearchRow>,
) -> ListWindowValue {
    ListWindowValue::of(read, |rows| {
        ListRows::ArtistSearch(rows.into_iter().map(|row| row.into_result().0).collect())
    })
}

/// One delivery of the merge finder's window: the people it holds, each with
/// the sections of their page.
pub fn resolve_person_merge_window(
    read: WindowRead<bae_views::DbArtistSearchRow>,
) -> ListWindowValue {
    ListWindowValue::of(read, |rows| {
        ListRows::PersonMerge(
            rows.into_iter()
                .map(|row| {
                    let (found, sections) = row.into_result();
                    bae_views::person_merge::MergeCandidate { found, sections }
                })
                .collect(),
        )
    })
}

/// The Storage Manager list's count as the list shows it: its releases, their
/// files' total size, and whether a search narrows it.
pub fn resolve_storage_count(counts: bae_views::StorageCounts) -> ListCount {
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
pub fn resolve_storage_window(read: WindowRead<bae_views::DbStorageRow>) -> ListWindowValue {
    ListWindowValue::of(read, |rows| {
        ListRows::Storage(
            rows.into_iter().map(bae_views::album_detail::StorageRow::from_raw).collect(),
        )
    })
}

/// The phones' list's count as the list shows it: its releases and their
/// files' total size.
pub fn resolve_phone_release_count(counts: bae_views::PhoneReleaseCounts) -> ListCount {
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
