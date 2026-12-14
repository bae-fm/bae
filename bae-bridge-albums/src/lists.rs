//! The album area's browse lists, their pages and what they deliver.

use bae_bridge_shared::lists::{values, view};

pub(crate) type ListRows = BridgeAlbumsListRows;
pub(crate) type ListCountExtra = BridgeAlbumsListCountExtra;
pub(crate) type ListReads = view::ListReads<ListRows>;
pub(crate) type ListViewHandle = view::ListViewHandle<ListRows>;
pub(crate) type ListWindowValue = values::ListWindowValue<ListRows>;
pub(crate) type LiveListWindow = values::LiveListWindow<ListRows>;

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

#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeAlbumsList {
    /// The album grid under `sort`, flat or grouped by artist.
    AlbumGrid { sort: Vec<crate::types::BridgeSortCriterion>, group_by_artist: bool },
    /// The artist list under `sort`.
    Artists { sort: Vec<crate::types::BridgeArtistSortCriterion> },
    /// The composer list under `sort`.
    Composers { sort: Vec<crate::types::BridgeComposerSortCriterion> },
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeAlbumsPagedList {
    /// The flat album grid under `sort`.
    AlbumGrid { sort: Vec<crate::types::BridgeSortCriterion> },
    /// The composer list under `sort`.
    Composers { sort: Vec<crate::types::BridgeComposerSortCriterion> },
    /// An album's tracks: its main release's, in playing order.
    AlbumTracks { album_id: String },
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeAlbumsListRows {
    Albums { rows: Vec<crate::types::BridgeAlbumAppearance> },
    Artists { rows: Vec<crate::types::BridgeArtistSummary> },
    Composers { rows: Vec<crate::types::BridgeComposerSummary> },
    AlbumTracks { rows: Vec<crate::types::BridgeListedTrack> },
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeAlbumsListCountExtra {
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
}

/// One delivery of the number of rows and the number of items they show.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbumsListCount {
    pub rows: u64,
    pub items: u64,
    pub extra: BridgeAlbumsListCountExtra,
}

#[cfg(test)]
#[path = "lists/view_tests.rs"]
mod view_tests;
