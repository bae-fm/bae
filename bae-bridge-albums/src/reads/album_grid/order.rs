//! The order of the album grid under a sort: the sort it sorts by first,
//! which a read takes as a choice of the column it orders by first, and the
//! sorts after it, which the read takes as parameters; and the keys that say
//! where a row is in it.

use crate::types::{BridgeSortCriterion, BridgeSortField};
use bae_bridge_shared::BridgeSortDirection;
use bae_store::list_windows::{OrderKey, SortValue};
use bae_store::DbError;

// One sort of the grid, a field one way, with the column of the order's rows
// that holds the field's term when the flat grid sorts by it first.
coven::choice!(SortCode {
    Title = title_sort_key,
    TitleBack = sort_title_back,
    Artist = sort_artist,
    ArtistBack = sort_artist_back,
    Year = sort_year,
    YearBack = sort_year_back,
    Added = created_at,
    AddedBack = sort_added_back
});

// The artists the grid grouped by artist sorts by first, ascending or
// descending, with the column of the order's rows that holds their term.
coven::choice!(GroupedSort { Artist = sort_artist, ArtistBack = sort_artist_back });

impl GroupedSort {
    /// The artists sorted as `sort`'s Artist criterion sorts them, else
    /// ascending.
    fn of(sort: &[BridgeSortCriterion]) -> Self {
        let artist = sort.iter().find(|criterion| criterion.field == BridgeSortField::Artist);
        match artist.map_or(BridgeSortDirection::Ascending, |criterion| criterion.direction) {
            BridgeSortDirection::Ascending => Self::Artist,
            BridgeSortDirection::Descending => Self::ArtistBack,
        }
    }
}

impl SortCode {
    fn of(criterion: &BridgeSortCriterion) -> Self {
        use BridgeSortDirection::{Ascending, Descending};
        use BridgeSortField::{Artist, DateAdded, Title, Year};
        match (criterion.field, criterion.direction) {
            (Title, Ascending) => Self::Title,
            (Title, Descending) => Self::TitleBack,
            (Artist, Ascending) => Self::Artist,
            (Artist, Descending) => Self::ArtistBack,
            (Year, Ascending) => Self::Year,
            (Year, Descending) => Self::YearBack,
            (DateAdded, Ascending) => Self::Added,
            (DateAdded, Descending) => Self::AddedBack,
        }
    }

    /// The code the order's fragments take for the sort.
    fn code(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::TitleBack => "title_back",
            Self::Artist => "artist",
            Self::ArtistBack => "artist_back",
            Self::Year => "year",
            Self::YearBack => "year_back",
            Self::Added => "added",
            Self::AddedBack => "added_back",
        }
    }
}

/// What the grid sorts by first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlbumLead {
    /// The flat grid, one row for each album.
    Flat(SortCode),
    /// The grid grouped by artist, one row for each album under each artist
    /// its credits show: the artists, ascending or descending.
    Grouped(GroupedSort),
}

/// How many values a key of the grid holds: the first term, the two terms of
/// each place after it, and the album's id.
const KEY_VALUES: usize = 8;

/// How many sorts can come after the first.
const LATER: usize = 3;

/// The grid's order under a sort, flat or grouped by artist. With no sort the
/// newest albums come first. Rows the sorts tie go by album id, so each row
/// has one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AlbumOrder {
    pub(crate) lead: AlbumLead,
    /// The sorts after the first, in turn.
    later: [Option<SortCode>; LATER],
}

impl AlbumOrder {
    /// The order under `sort`, which sorts by each field once: a field's
    /// second criterion could tell apart no rows its first ties.
    pub(crate) fn new(sort: &[BridgeSortCriterion], group_by_artist: bool) -> Self {
        let mut criteria: Vec<&BridgeSortCriterion> = Vec::new();
        for criterion in sort {
            if !criteria.iter().any(|taken| taken.field == criterion.field) {
                criteria.push(criterion);
            }
        }
        let mut codes = criteria.iter().map(|criterion| SortCode::of(criterion));
        let (lead, later) = if group_by_artist {
            let mut later: Vec<SortCode> = criteria
                .iter()
                .filter(|criterion| criterion.field != BridgeSortField::Artist)
                .map(|criterion| SortCode::of(criterion))
                .collect();
            if sort.is_empty() {
                later.push(SortCode::AddedBack);
            }
            (AlbumLead::Grouped(GroupedSort::of(sort)), later)
        } else {
            let first = codes.next().unwrap_or(SortCode::AddedBack);
            (AlbumLead::Flat(first), codes.collect())
        };
        let mut places = [None; LATER];
        for (place, code) in places.iter_mut().zip(later) {
            *place = Some(code);
        }
        Self { lead, later: places }
    }

    /// The flat grid's order under `sort`, with the sort it sorts by first.
    pub(crate) fn flat(sort: &[BridgeSortCriterion]) -> (SortCode, Self) {
        let order = Self::new(sort, false);
        (order.first(), order)
    }

    /// The sort the grid sorts by first.
    fn first(&self) -> SortCode {
        match self.lead {
            AlbumLead::Flat(first) => first,
            AlbumLead::Grouped(GroupedSort::Artist) => SortCode::Artist,
            AlbumLead::Grouped(GroupedSort::ArtistBack) => SortCode::ArtistBack,
        }
    }

    /// The code of the first sort, then of each place after it, empty for a
    /// place no sort takes: the parameters the order's fragments take.
    pub(super) fn codes(&self) -> [String; LATER + 1] {
        let code = |sort: Option<SortCode>| sort.map_or("", SortCode::code).to_string();
        let [second, third, fourth] = self.later;
        [code(Some(self.first())), code(second), code(third), code(fourth)]
    }

    /// The values `key` names. Only the grid's reads make its keys.
    pub(super) fn values_of(key: &OrderKey) -> Result<[SortValue; KEY_VALUES], DbError> {
        key.values_array()
            .ok_or_else(|| DbError::unreadable("an album grid key", key.values().len()))
    }
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;
