//! Where an album's card is in the album grid: its position, and when the
//! grid groups by artist, the artist whose group holds it. The grid reads it
//! live to draw the open album's detail under the row that holds its card,
//! and to scroll a revealed album's card into view. A shift-click reads the
//! albums of the cards between two cards.

use super::list::album_ids_between_on;
use super::numbered_reads::{
    FlatAlbumPlaceReadParams, FlatAlbumPlaceReadRow, GroupedAlbumPlaceReadParams,
    GroupedAlbumPlaceReadRow,
};
use super::order::{AlbumLead, AlbumOrder};
use super::*;
use crate::BridgeAlbumCard;

/// Follow where the album `album_id`'s card is in the grid under `sort`, flat
/// or grouped by artist, again after each write that moves it: its card in
/// the group of the artist `section` when that group holds one, else its
/// first card. `None` when the grid shows no card of the album.
pub fn subscribe_album_place(
    store: &Store,
    sort: &[BridgeSortCriterion],
    album_id: &str,
    group_by_artist: bool,
    section: Option<&str>,
) -> coven::LiveQuery<Option<BridgeAlbumPlace>, DbError> {
    let order = AlbumOrder::new(sort, group_by_artist);
    let [first, second, third, fourth] = order.codes();
    let cards = cards_parameter(&[AlbumCard { album_id, section_id: section }]);
    match order.lead {
        AlbumLead::Flat(sort) => store
            .subscribe(FlatAlbumPlaceReadParams { sort, first, second, third, fourth, cards })
            .process(|rows| Ok(FlatAlbumPlaceReadRow::records(rows)?)),
        AlbumLead::Grouped(sort) => store
            .subscribe(GroupedAlbumPlaceReadParams { sort, first, second, third, fourth, cards })
            .process(|rows| Ok(GroupedAlbumPlaceReadRow::records(rows)?)),
    }
}

/// The albums of the grid's cards from the card `from` to the card `to`, both
/// included, in the grid's order under `sort`, flat or grouped by artist,
/// each album once: what a shift-click selects. Each card is its album's card
/// in its artist's group when that group holds one, else the album's first
/// card. With no card of `from`'s album, the albums are `to`'s alone; with no
/// card of `to`'s, there are none.
pub async fn album_ids_between(
    store: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
    from: AlbumCard<'_>,
    to: AlbumCard<'_>,
) -> Result<Vec<String>, DbError> {
    let order = AlbumOrder::new(sort, group_by_artist);
    let cards = cards_parameter(&[from, to]);
    store.read(move |sql| album_ids_between_on(&sql, &order, cards)).await
}

/// One card of the album grid: the album's card in the group of the artist
/// `section_id` when the grid groups by artist and that group holds one,
/// else the album's first card.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct AlbumCard<'a> {
    pub album_id: &'a str,
    pub section_id: Option<&'a str>,
}

impl<'a> From<&'a BridgeAlbumCard> for AlbumCard<'a> {
    fn from(card: &'a BridgeAlbumCard) -> Self {
        Self { album_id: &card.album_id, section_id: card.section_id.as_deref() }
    }
}

/// `cards` as the reads that find them take them: a JSON array.
pub(super) fn cards_parameter(cards: &[AlbumCard<'_>]) -> String {
    serde_json::to_string(cards).expect("album cards serialize as JSON")
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
