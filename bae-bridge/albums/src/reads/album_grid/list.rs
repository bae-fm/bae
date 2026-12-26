//! The album grid's reads: its counts, its artists' sections and which chosen
//! albums it no longer lists; and, for its order under a sort, its window, its
//! page, the rows before a key, the key at a position, where an album's card
//! is, the albums between two cards, chosen albums in its order and every
//! album. Each is one read for the flat grid and one for the grid grouped by
//! artist, which take the sort the grid sorts by first as a choice.
//!
//! Its tables and the triggers keeping them are `listing.sql`.

use super::order::{AlbumLead, AlbumOrder, GroupedSort, SortCode};
use super::place::{cards_parameter, AlbumCard};
use super::*;
use crate::lists::WindowGroups;
use crate::{BridgeAlbumCard, BridgeAlbumMarkedRow, BridgeAlbumWindowRow};
use bae_bridge_shared::lists::values::MarkedWindow;
use bae_store::list_windows::{
    sql_bound, window_with_start, RowsBefore, RowsWithStart, WindowWithStart,
};
use bae_store::{statement_optional, statement_rows, WindowRead};

use super::key_reads::*;
use super::numbered_reads::*;
use super::page_reads::*;
use super::position_reads::*;
use super::top_reads::*;
use super::window_reads::*;

// The flat grid's counts: its albums, each of which is one row, and whether
// the library holds a track.
coven::read!(
    FlatAlbumCounts { albums: u64, can_shuffle: bool },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::AlbumListing AS listing) AS albums,
           EXISTS (SELECT 1 FROM @bae_records::records::spread_fragments::TrackRow AS track)
               AS can_shuffle
"#
);

// The counts of the grid grouped by artist: its albums; its rows, one for
// each album under each of its artists, the sum of the artists' album counts;
// and whether the library holds a track.
coven::read!(
    GroupedAlbumCounts { albums: u64, appearances: u64, can_shuffle: bool },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::AlbumListing AS listing) AS albums,
           (SELECT COALESCE(SUM(artist.album_count), 0) FROM @bae_views::fragments::ArtistListing AS artist)
               AS appearances,
           EXISTS (SELECT 1 FROM @bae_records::records::spread_fragments::TrackRow AS track)
               AS can_shuffle
"#
);

/// How many rows the album grid has, flat or grouped by artist, and whether
/// the library has a track to shuffle, live.
pub(crate) fn subscribe_album_counts(
    store: &Store,
    group_by_artist: bool,
) -> coven::LiveQuery<AlbumCounts, DbError> {
    match group_by_artist {
        true => store
            .subscribe_row(GroupedAlbumCountsParams {})
            .process(|row| Ok(grouped_counts_of(row))),
        false => {
            store.subscribe_row(FlatAlbumCountsParams {}).process(|row| Ok(flat_counts_of(row)))
        }
    }
}

/// The counts of the grid grouped by artist, as their row holds them.
fn grouped_counts_of(row: GroupedAlbumCountsRow) -> AlbumCounts {
    AlbumCounts {
        albums: row.albums,
        rows: row.appearances,
        can_shuffle: row.can_shuffle,
        grouped: true,
        every_card_shows_artist_line: false,
    }
}

/// The counts of the flat grid, as their row holds them.
fn flat_counts_of(row: FlatAlbumCountsRow) -> AlbumCounts {
    AlbumCounts {
        albums: row.albums,
        rows: row.albums,
        can_shuffle: row.can_shuffle,
        grouped: false,
        every_card_shows_artist_line: true,
    }
}

// For each artist of the grid grouped by artist under the sorts `first` to
// `fourth`, a JSON array with one entry for each of its albums in the grid's
// order: whether the album credits another artist too, so its card shows an
// artist line, by the credits the grid's window reads beside the artist
// (`AlbumCreditsBeside`).
coven::fragment!(
    ArtistLines(first: String, second: String, third: String, fourth: String) {
        lines_artist_id: sql,
        flags: sql
    },
    r#"
    SELECT numbered.section_id AS lines_artist_id,
           json_group_array(json(CASE WHEN beside.credits IS NOT NULL THEN 'true' ELSE 'false' END)
                            ORDER BY numbered.position) AS flags
    FROM @crate::reads::album_grid::order_fragments::GroupedAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered
    CROSS JOIN @bae_records::records::fragments::AlbumCreditsBeside AS beside
            ON beside.beside_album_id = numbered.album_id
           AND beside.beside_person_id = numbered.section_id
    GROUP BY numbered.section_id
"#
);

// The sections of the grid grouped by artist with the artists ascending, the
// albums in each group ordered by the sorts `first` to `fourth`: each artist
// in the grouped order with its name, where its albums start in the grid's
// rows, how many there are, whether each one's card shows an artist line and
// the version of its picture. Each artist the list shows has an album, so each
// has its flags.
coven::read!(
    AscendingArtistSections(
        first: String,
        second: String,
        third: String,
        fourth: String
    ) {
        first_position: u64,
        artist_lines: json<Vec<bool>>,
        image_version: Option<String>
    }
    record Vec<BridgeLibraryBrowseSection> {
        id = person_id,
        title = name,
        image: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(person_id, image_version),
        first_position,
        album_count: u64 = checked album_count,
        artist_lines,
    },
    r#"
    SELECT artist.person_id, artist.name,
           SUM(artist.album_count) OVER (
               ORDER BY artist.sort_name_sort_key, artist.person_id ROWS UNBOUNDED PRECEDING)
               - artist.album_count AS first_position,
           artist.album_count,
           lines.flags AS artist_lines,
           (SELECT image.version
            FROM @bae_records::records::files::PersonImageVersion AS image
            WHERE image.id = artist.person_id) AS image_version
    FROM @bae_views::fragments::ArtistListing AS artist
    JOIN @crate::reads::album_grid::list::ArtistLines(
             first: :first, second: :second, third: :third, fourth: :fourth) AS lines
           ON lines.lines_artist_id = artist.person_id
    ORDER BY artist.sort_name_sort_key, artist.person_id
"#
);

// [`AscendingArtistSections`] with the artists descending.
coven::read!(
    DescendingArtistSections(
        first: String,
        second: String,
        third: String,
        fourth: String
    ) {
        first_position: u64,
        artist_lines: json<Vec<bool>>,
        image_version: Option<String>
    }
    record Vec<BridgeLibraryBrowseSection> {
        id = person_id,
        title = name,
        image: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(person_id, image_version),
        first_position,
        album_count: u64 = checked album_count,
        artist_lines,
    },
    r#"
    SELECT artist.person_id, artist.name,
           SUM(artist.album_count) OVER (
               ORDER BY artist.sort_name_sort_key DESC, artist.person_id DESC
               ROWS UNBOUNDED PRECEDING)
               - artist.album_count AS first_position,
           artist.album_count,
           lines.flags AS artist_lines,
           (SELECT image.version
            FROM @bae_records::records::files::PersonImageVersion AS image
            WHERE image.id = artist.person_id) AS image_version
    FROM @bae_views::fragments::ArtistListing AS artist
    JOIN @crate::reads::album_grid::list::ArtistLines(
             first: :first, second: :second, third: :third, fourth: :fourth) AS lines
           ON lines.lines_artist_id = artist.person_id
    ORDER BY artist.sort_name_sort_key DESC, artist.person_id DESC
"#
);

/// The sections of the grid grouped by artist under `order`, the artists in
/// its direction, live.
pub(crate) fn subscribe_sections(
    store: &Store,
    order: &AlbumOrder,
) -> coven::LiveQuery<Vec<BridgeLibraryBrowseSection>, DbError> {
    let [first, second, third, fourth] = order.codes();
    match order.lead {
        AlbumLead::Grouped(GroupedSort::Artist) => store
            .subscribe(AscendingArtistSectionsParams { first, second, third, fourth })
            .process(|rows| Ok(AscendingArtistSectionsRow::records(rows)?)),
        AlbumLead::Grouped(GroupedSort::ArtistBack) => store
            .subscribe(DescendingArtistSectionsParams { first, second, third, fourth })
            .process(|rows| Ok(DescendingArtistSectionsRow::records(rows)?)),
        AlbumLead::Flat(_) => unreachable!("the artist sections are of the grouped grid's order"),
    }
}

// The ids of `requested`, a JSON array of album ids, that the grid does not
// show, in id order: the grid shows an album that has a listing row.
coven::read!(
    UnshownAlbums(requested: String) { album_id: String },
    r#"
    SELECT requested.value AS album_id
    FROM json_each(:requested) AS requested
    WHERE requested.value IS NOT NULL
      AND NOT EXISTS (SELECT 1 FROM @bae_views::fragments::AlbumListing AS listing
                      WHERE listing.album_id = requested.value)
    ORDER BY requested.value
"#
);

/// The read of the albums of `requested` that the grid does not show, by id.
pub(crate) fn unshown_albums_read(
    requested: &std::collections::BTreeSet<String>,
) -> UnshownAlbumsParams {
    let requested = serde_json::to_string(requested).expect("album ids serialize as JSON");
    UnshownAlbumsParams { requested }
}

/// The key a row of a read with the columns `key_0` on says it is at.
macro_rules! key_of {
    ($row:ident) => {
        OrderKey::new(vec![
            $row.key_0, $row.key_1, $row.key_2, $row.key_3, $row.key_4, $row.key_5, $row.key_6,
            $row.key_7,
        ])
    };
}

/// A row of the grid's window as its read returns it: the row's key, its
/// album's card, grouped by artist the artist in whose group it stands with the
/// album's other credits, and the places,
/// among the cards asked about, of those the row is.
pub(crate) type WindowRow = (
    OrderKey,
    AlbumGridCard,
    Option<(String, bae_records::records::fragments::AlbumCreditsBeside)>,
    Vec<usize>,
);

/// One window of the grid as the screen shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumWindowRead {
    /// The window and its rows, each with its key.
    pub read: WindowRead<BridgeAlbumAppearance>,
    /// Each card asked about, in the order asked, with its row among the
    /// window's rows.
    pub marked_rows: Vec<BridgeAlbumMarkedRow>,
    /// The artists' groups the window's rows are in, none in the flat grid.
    pub groups: WindowGroups,
}

/// The read of the grid's `window` under `order`: its rows, with which of
/// `cards` each is, and how many rows come before its key.
pub(crate) fn album_window_read(
    order: &AlbumOrder,
    window: &ListWindow,
    cards: &[BridgeAlbumCard],
) -> Result<WindowWithStart<coven::ReadAs<WindowRow>, RowsBefore>, DbError> {
    let rows = album_rows_read(order, window, cards)?;
    window_with_start(window, rows, |key| albums_before_read(order, key))
}

/// The read of the grid's rows in `window` under `order`, each with its key
/// and with which of `cards` it is. A window from the top reads from the
/// order's first row, and one from a key from the key's row.
fn album_rows_read(
    order: &AlbumOrder,
    window: &ListWindow,
    cards: &[BridgeAlbumCard],
) -> Result<coven::ReadAs<WindowRow>, DbError> {
    let [first, second, third, fourth] = order.codes();
    let limit = sql_bound(window.limit);
    let cards = cards_parameter(&cards.iter().map(AlbumCard::from).collect::<Vec<_>>());
    macro_rules! rows {
        ($statement:expr, |$row:ident| $beside:expr) => {
            coven::ReadAs::new($statement, |$row| {
                (key_of!($row), $row.shown, $beside, $row.marked_cards)
            })
        };
    }
    let Some(from) = &window.from else {
        return Ok(match order.lead {
            AlbumLead::Flat(sort) => {
                rows!(FlatTopParams { sort, first, second, third, fourth, limit, cards }, |row| {
                    None
                })
            }
            AlbumLead::Grouped(sort) => rows!(
                GroupedTopParams { sort, first, second, third, fourth, limit, cards },
                |row| Some((row.section_id, row.beside))
            ),
        });
    };
    let [key_0, key_1, key_2, key_3, key_4, key_5, key_6, key_7] = AlbumOrder::values_of(from)?;
    macro_rules! from_key {
        ($params:ident, $sort:expr, |$row:ident| $beside:expr) => {
            rows!(
                $params {
                    sort: $sort,
                    first,
                    second,
                    third,
                    fourth,
                    limit,
                    key_0,
                    key_1,
                    key_2,
                    key_3,
                    key_4,
                    key_5,
                    key_6,
                    key_7,
                    cards,
                },
                |$row| $beside
            )
        };
    }
    Ok(match order.lead {
        AlbumLead::Flat(sort) => from_key!(FlatWindowParams, sort, |row| None),
        AlbumLead::Grouped(sort) => {
            from_key!(GroupedWindowParams, sort, |row| Some((row.section_id, row.beside)))
        }
    })
}

/// `request`'s window from what the grid's read returned, its rows as the
/// grid shows them: grouped by artist, a card's artist line is the album's
/// other credits.
pub(crate) fn album_window_of(
    request: &MarkedWindow<Vec<BridgeAlbumCard>>,
    read: RowsWithStart<WindowRow, RowsBefore>,
) -> Result<AlbumWindowRead, DbError> {
    let rows = &read.0;
    let marked_rows = request
        .marks
        .iter()
        .enumerate()
        .map(|(place, card)| {
            let row = rows.iter().position(|(.., places)| places.contains(&place)).map(|index| {
                let section_id = rows[index].2.as_ref().map(|(section, _)| section.clone());
                BridgeAlbumWindowRow { index: index as u64, section_id }
            });
            BridgeAlbumMarkedRow { card: card.clone(), row }
        })
        .collect();
    // A key's first value is its artist's in the grid grouped by artist.
    let artist_of = |key: &OrderKey| key.values().first().cloned();
    let mut groups = WindowGroups {
        first_rows: Vec::new(),
        begins_in_key_group: rows.first().is_some_and(|(first, ..)| {
            request.window.from.as_ref().is_some_and(|from| artist_of(from) == artist_of(first))
        }),
    };
    let mut row = 0;
    let read = WindowRead::of(&request.window, read, |(key, shown, group, _places)| {
        let mut appearance = shown.record()?;
        if let Some((section_id, beside)) = group {
            appearance.display_artist_line = beside.into_line()?;
            if groups.first_rows.last().is_none_or(|(last, _)| *last != section_id) {
                groups.first_rows.push((section_id, row));
            }
        }
        row += 1;
        Ok((appearance, key))
    })?;
    Ok(AlbumWindowRead { read, marked_rows, groups })
}

/// The read of the cards of the flat grid sorted first by `first` under
/// `order`, at the places `page` names.
pub(crate) fn album_page_read(
    first_sort: SortCode,
    order: &AlbumOrder,
    page: ListPage,
) -> coven::ReadAs<AlbumGridCard> {
    let [first, second, third, fourth] = order.codes();
    let statement = FlatPageParams {
        sort: first_sort,
        first,
        second,
        third,
        fourth,
        offset: sql_bound(page.offset),
        limit: sql_bound(page.limit),
    };
    coven::ReadAs::new(statement, |row| row.shown)
}

/// How many rows of the grid under `order` come before the row at `key`.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn albums_before_on(
    sql: &ReadContext<'_>,
    order: &AlbumOrder,
    key: &OrderKey,
) -> Result<u64, DbError> {
    let before = sql.reads(&albums_before_read(order, key)?)?;
    Ok(bae_store::exactly_one::<coven::ReadAs<RowsBefore>, _>(before)?.row)
}

/// The read of how many rows of the grid under `order` come before the row
/// at `key`, and before its artist's group.
pub(crate) fn albums_before_read(
    order: &AlbumOrder,
    key: &OrderKey,
) -> Result<coven::ReadAs<RowsBefore>, DbError> {
    let values = AlbumOrder::values_of(key)?;
    let [first, second, third, fourth] = order.codes();
    let [key_0, key_1, key_2, key_3, key_4, key_5, key_6, key_7] = values;
    macro_rules! before {
        ($params:ident, $sort:expr, |$row:ident| $group:expr) => {
            coven::ReadAs::new(
                $params {
                    sort: $sort,
                    first,
                    second,
                    third,
                    fourth,
                    key_0,
                    key_1,
                    key_2,
                    key_3,
                    key_4,
                    key_5,
                    key_6,
                    key_7,
                },
                |$row| RowsBefore { row: $row.rows_before, group: $group },
            )
        };
    }
    Ok(match order.lead {
        AlbumLead::Flat(sort) => before!(FlatBeforeParams, sort, |row| 0),
        AlbumLead::Grouped(sort) => before!(GroupedBeforeParams, sort, |row| row.group_start),
    })
}

/// The key of the row at `position` of the grid under `order`, or of its last
/// row when it ends before it; `None` for an empty grid.
pub(crate) fn album_key_at_on(
    sql: &ReadContext<'_>,
    order: &AlbumOrder,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let [first, second, third, fourth] = order.codes();
    let position = sql_bound(position);
    Ok(match order.lead {
        AlbumLead::Flat(sort) => statement_optional(
            sql,
            &FlatKeyAtParams { sort, first, second, third, fourth, position },
        )?
        .map(|row| key_of!(row)),
        AlbumLead::Grouped(sort) => statement_optional(
            sql,
            &GroupedKeyAtParams { sort, first, second, third, fourth, position },
        )?
        .map(|row| key_of!(row)),
    })
}

/// Runs the flat or the grouped one of two reads over the numbered cards, as
/// `order` is, binding its sorts and the fields given.
macro_rules! numbered {
    ($sql:expr, $order:expr, $flat:ident, $grouped:ident
     { $($field:ident: $value:expr),* }, $map:expr) => {{
        let [first, second, third, fourth] = $order.codes();
        match $order.lead {
            AlbumLead::Flat(_) => statement_rows(
                $sql,
                &$flat { first, second, third, fourth, $($field: $value),* },
            )?
            .into_iter()
            .map($map)
            .collect::<Vec<_>>(),
            AlbumLead::Grouped(_) => statement_rows(
                $sql,
                &$grouped { first, second, third, fourth, $($field: $value),* },
            )?
            .into_iter()
            .map($map)
            .collect::<Vec<_>>(),
        }
    }};
}

/// The albums of the grid's cards under `order` from the first card of `cards`,
/// a JSON array of two cards, to the second, both included, each album once.
pub(crate) fn album_ids_between_on(
    sql: &ReadContext<'_>,
    order: &AlbumOrder,
    cards: String,
) -> Result<Vec<String>, DbError> {
    Ok(numbered!(
        sql,
        order,
        FlatAlbumsBetweenParams,
        GroupedAlbumsBetweenParams { cards: cards },
        |row| row.album_id
    ))
}

/// A track of the primary release of an album the grid lists, or, with no
/// track, a release that has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AlbumTrackRow {
    pub(crate) album_id: String,
    pub(crate) release_id: String,
    pub(crate) track_id: Option<String>,
}

/// The tracks of the albums of `album_ids` the grid under `order` lists, each
/// album once at its first card, in the grid's order.
pub(crate) fn album_tracks_in_order_on(
    sql: &ReadContext<'_>,
    order: &AlbumOrder,
    album_ids: &[String],
) -> Result<Vec<AlbumTrackRow>, DbError> {
    let albums = serde_json::to_string(album_ids).expect("album ids serialize as JSON");
    Ok(numbered!(
        sql,
        order,
        FlatAlbumTracksInOrderParams,
        GroupedAlbumTracksInOrderParams { albums: albums },
        |row| AlbumTrackRow {
            album_id: row.album_id,
            release_id: row.release_id,
            track_id: row.track_id
        }
    ))
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
