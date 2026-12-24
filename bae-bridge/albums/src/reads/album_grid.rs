//! The album grid: its rows, pages, count, artist sections, positions, jumps
//! and selection, and an album as a media browser's item shows it.

use crate::types::{
    BridgeAlbum, BridgeAlbumPlace, BridgeLibraryBrowseSection, BridgeSortCriterion,
};
use bae_bridge_shared::lists::values::{MarkedWindow, RowsBefore};
use bae_bridge_shared::reads::album_card::{album_of, AlbumGridCard};
use bae_bridge_shared::BridgeAlbumAppearance;
use bae_store::list_windows::OrderKey;
use bae_store::{exactly_one, DbError, ListPage, ListWindow, ReadContext, Store};
use std::collections::BTreeSet;

mod key_reads;
pub mod list;
pub mod numbered_reads;
pub(super) mod order;
mod order_fragments;
mod page_reads;
mod place;
mod position_reads;
mod top_reads;
mod window_reads;
pub use list::AlbumWindowRead;
use list::{
    album_key_at_on, album_page_read, album_tracks_in_order_on, album_window_of, album_window_read,
    albums_before_read, subscribe_album_counts, subscribe_sections, unshown_albums_read,
};
use order::AlbumOrder;
pub use place::{album_ids_between, subscribe_album_place, AlbumCard};

// The album `album` as the grid lists it; no row for an album the grid
// doesn't list.
coven::read!(
    ListedAlbumSummary(album: String),
    r#"
    SELECT summary.*
    FROM @bae_views::fragments::AlbumListing AS listing
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS summary
            ON summary.summary_album_id = listing.album_id
    WHERE listing.album_id = :album
"#
);

// Each artist the artist list shows, with its count of albums, by name.
#[cfg(test)]
coven::read!(
    EveryArtistListing { person_id: String, album_count: i64 },
    r#"
    SELECT listed.person_id, listed.album_count
    FROM @bae_views::fragments::ArtistListing AS listed
    ORDER BY listed.name_sort_key, listed.person_id
"#
);

/// How many rows the album grid has, and whether the library has a track to
/// shuffle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlbumCounts {
    /// The albums.
    pub albums: u64,
    /// The grid's rows: the albums, or grouped by artist an appearance of
    /// each album under each of its artists.
    pub rows: u64,
    /// Whether the library has at least one track, so Shuffle Library has
    /// something to play.
    pub can_shuffle: bool,
    /// Whether the grid groups its rows by artist, so the grid lays them out
    /// from the read that counts them.
    pub grouped: bool,
    /// Whether every card of the grid shows an artist line: the flat grid's
    /// do, and the grid grouped by artist names the cards that do in the
    /// sections' read.
    pub every_card_shows_artist_line: bool,
}

/// Follow one window of the album grid under `sort`, flat or grouped by
/// artist: the rows from the window's key on in the grid's order, with the
/// row of each of `cards`. A new request changes the window or the cards.
pub fn subscribe_album_window(
    store: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
    window: ListWindow,
    cards: Vec<crate::BridgeAlbumCard>,
) -> coven::ReconfigurableLiveQuery<
    MarkedWindow<Vec<crate::BridgeAlbumCard>>,
    AlbumWindowRead,
    DbError,
> {
    let order = AlbumOrder::new(sort, group_by_artist);
    store
        .subscribe_reconfigurable(MarkedWindow { window, marks: cards }, move |request| {
            album_window_read(&order, &request.window, &request.marks)
        })
        .process(album_window_of)
}

/// Follow one page of the flat album grid under `sort`: the albums from the
/// page's first place, as the grid shows them.
pub fn subscribe_album_page(
    store: &Store,
    sort: &[BridgeSortCriterion],
    page: ListPage,
) -> coven::LiveQuery<Vec<BridgeAlbumAppearance>, DbError> {
    let (first, order) = AlbumOrder::flat(sort);
    store.subscribe(album_page_read(first, &order, page)).process(|cards| {
        cards.into_iter().map(|card| Ok(card.record()?)).collect::<Result<_, DbError>>()
    })
}

/// Follow how many rows the album grid has: its albums, and flat or grouped
/// by artist, its rows, which grouped is an album under each of its artists.
/// The count is a query of its own, apart from the window's rows, because
/// adding or removing any album changes it.
pub fn subscribe_album_count(
    store: &Store,
    group_by_artist: bool,
) -> coven::LiveQuery<AlbumCounts, DbError> {
    subscribe_album_counts(store, group_by_artist)
}

/// Follow how many rows of the album grid come before the row at a key, and
/// grouped by artist before its artist's group, counts over index ranges; a
/// new key changes this query's request instead of opening another query.
pub fn subscribe_album_position(
    store: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
    initial: OrderKey,
) -> coven::ReconfigurableLiveQuery<OrderKey, RowsBefore, DbError> {
    let order = AlbumOrder::new(sort, group_by_artist);
    store
        .subscribe_reconfigurable(initial, move |key| albums_before_read(&order, key))
        .process(|_, before| exactly_one::<coven::ReadAs<RowsBefore>, _>(before))
}

/// The key of the row at `position` of the album grid, or of its last row
/// when it ends before it; `None` for an empty grid.
pub async fn album_key_at(
    store: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let order = AlbumOrder::new(sort, group_by_artist);
    store.read(move |sql| album_key_at_on(&sql, &order, position)).await
}

/// Follow the artist sections of the album grid grouped by artist under
/// `sort`: each artist's heading, where its albums start and which of them
/// show an artist line, read again whenever what they read changes.
pub fn subscribe_album_sections(
    store: &Store,
    sort: &[BridgeSortCriterion],
) -> coven::LiveQuery<Vec<BridgeLibraryBrowseSection>, DbError> {
    subscribe_sections(store, &AlbumOrder::new(sort, true))
}

/// Follow which of the albums `initial` names, the grid's multi-selection,
/// the library no longer shows, by id. The selection changes by pointing the
/// same query at new ids through its request handle, not by opening another
/// one.
pub fn subscribe_album_selection(
    store: &Store,
    initial: BTreeSet<String>,
) -> coven::ReconfigurableLiveQuery<BTreeSet<String>, Vec<String>, DbError> {
    store
        .subscribe_reconfigurable(initial, |requested| Ok(unshown_albums_read(requested)))
        .process(|_, rows| Ok(rows.into_iter().map(|row| row.album_id).collect()))
}

/// The tracks of the albums of `album_ids` the grid under `sort` lists, each
/// album once at its first card, in the grid's order, grouped by artist when
/// `group_by_artist`.
pub(crate) async fn album_tracks_in_browse_order(
    store: &Store,
    sort: &[BridgeSortCriterion],
    album_ids: Vec<String>,
    group_by_artist: bool,
) -> Result<Vec<list::AlbumTrackRow>, DbError> {
    let order = AlbumOrder::new(sort, group_by_artist);
    store.read(move |sql| album_tracks_in_order_on(&sql, &order, &album_ids)).await
}

/// The ids of the tracks of the albums of `album_ids` the grid under `sort`
/// lists, in the order of [`album_tracks_in_browse_order`]; an album with no
/// track adds none.
pub async fn album_track_ids_in_browse_order(
    store: &Store,
    sort: &[BridgeSortCriterion],
    album_ids: Vec<String>,
    group_by_artist: bool,
) -> Result<Vec<String>, DbError> {
    let rows = album_tracks_in_browse_order(store, sort, album_ids, group_by_artist).await?;
    Ok(rows.into_iter().filter_map(|row| row.track_id).collect())
}

/// The album `album_id` as a media browser's item shows it, read once; `None`
/// when the album grid doesn't list it.
pub async fn find_album_item(
    store: &Store,
    album_id: &str,
) -> Result<Option<BridgeAlbum>, DbError> {
    let statement = ListedAlbumSummaryParams { album: album_id.to_string() };
    store
        .read(move |sql| {
            bae_store::statement_optional(&sql, &statement)?
                .map(|row| album_of(row.summary))
                .transpose()
        })
        .await
}

#[cfg(test)]
#[path = "album_grid_tests.rs"]
mod tests;
