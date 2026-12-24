//! The album area's browse lists, their pages and what they deliver.

use bae_bridge_shared::lists::{values, view};

pub(crate) type ListRows = BridgeAlbumsListRows;
/// What a screen marks among the rows of a list's window: the cards of the
/// albums the album grid marks.
pub(crate) type ListMarks = Vec<BridgeAlbumCard>;
pub(crate) type ListReads = view::ListReads<ViewRows, ListMarks>;
pub(crate) type ListViewHandle = view::ListViewHandle<ViewRows, ListMarks>;
pub(crate) type ListWindowValue = values::ListWindowValue<ViewRows>;
pub(crate) type LiveListWindow = values::LiveListWindow<ViewRows>;
pub(crate) type LiveMarkedListWindow = values::LiveMarkedListWindow<ViewRows, ListMarks>;

/// The rows of a list's window as its view delivers them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ViewRows {
    pub(crate) rows: ListRows,
    /// Which of `rows` are the cards the screen set, which only the album
    /// grid's window says.
    pub(crate) marked_rows: Vec<BridgeAlbumMarkedRow>,
}

impl ViewRows {
    /// The rows of a list whose window marks none.
    pub(crate) fn unmarked(rows: ListRows) -> Self {
        Self { rows, marked_rows: Vec::new() }
    }
}

/// One card of the album grid: the album's card, and grouped by artist the
/// one in the group of the artist `section_id` when that group holds the
/// album, else the album's first card. The flat grid has one card of each
/// album, whichever section the card names.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbumCard {
    pub album_id: String,
    pub section_id: Option<String>,
}

/// A card the screen set, with its row among the window's rows: `None` when
/// the window doesn't contain the card.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbumMarkedRow {
    pub card: BridgeAlbumCard,
    pub row: Option<BridgeAlbumWindowRow>,
}

/// One row among the window's rows.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbumWindowRow {
    pub index: u64,
    /// The artist in whose group the row stands, from the same read as the
    /// index; `None` in the flat grid.
    pub section_id: Option<String>,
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

/// One delivery of a list's count: how many rows it has, which sizes its
/// scroll view, and what changes with them.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbumsListCount {
    pub rows: u64,
    /// How many distinct items the rows show: the album grid's albums, which
    /// grouped by artist show once under each of their artists, and the row
    /// count for every other list.
    pub items: u64,
    pub extra: BridgeAlbumsListCountExtra,
}

#[cfg(test)]
#[path = "lists/view_tests.rs"]
mod view_tests;
