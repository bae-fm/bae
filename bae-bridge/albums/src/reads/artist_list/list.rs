//! The artist list's reads: its windows, positions and jumps under
//! the person's sort of up to 2 criteria, and its length.
//!
//! Each term of an order sorts ascending and none is NULL, and the id comes
//! last, which tells every two rows apart. The first criterion's term is a
//! column: a descending one is generated to sort ascending (`artist.sql`), a
//! count negated, and the name's key written in hex, which sorts ascending in
//! the `descending` collation. A key is a row's value for each term, and its
//! id.
//!
//! SQLite fixes the columns a statement's index leads with, so each read takes
//! the first criterion's column as its choice, and there is a read for each
//! kind of order:
//!
//! - `ByName`: the name, then the album count when the person stacks it. The
//!   index has the name and the id, and few artists share a name.
//! - `ByAlbums` and `ByAlbumsNameBack`: the album count, then the name
//!   ascending or descending, each with an index of the whole order.
//!
//! So a window reads its own rows and those that tie with them on the
//! index's columns, however many artists have one count.
//!
//! A window has a statement that reads from a key, and one with no key that
//! reads from the order's first row, for a window from the list's top. Its live
//! query reads the window's rows and, for a window that starts at a key, counts
//! the rows before the key, and coven reruns both statements for a write that
//! either one reads. Under an ascending first criterion, each reads its own
//! side of the key, and a full window's rows end at its last row. coven narrows
//! a WHERE by stored columns alone, so under a descending count, whose column
//! is generated, the rows' statement reads the rows before the window's start
//! too, and the count reads the whole list. Under the name descending, whose
//! generated column is in a collation of its own, coven narrows neither bound,
//! so any write to the list reruns a window's query.

use super::*;
use crate::reads::list_sort::{count_sign, row_key, row_key_values, stacked};
use bae_bridge_shared::reads::person_rows::ArtistRow;
use bae_store::list_windows::{
    sql_bound, window_with_start, Keyed, RowsWithStart, SortValue, WindowWithStart,
};
use bae_store::statement_optional;

// The columns that sort the names each way.
coven::choice!(ArtistNames { Ascending = name_sort_key, Descending = sort_name_back });

// The columns that sort the album counts each way.
coven::choice!(ArtistCounts { Ascending = album_count, Descending = sort_albums_back });

/// The order of the artist list, as its statements take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArtistOrder {
    /// By name, then by the album count `by_albums` times, 0 when the person
    /// doesn't sort by it.
    Name { sort: ArtistNames, by_albums: i64 },
    /// By album count, then by name ascending.
    Albums { sort: ArtistCounts },
    /// By album count, then by name descending.
    AlbumsNameBack { sort: ArtistCounts },
}

/// The artist list's sort as its statements take it. A sort of no criteria is
/// the names, ascending.
pub(crate) fn artist_sort(sort: &[BridgeArtistSortCriterion]) -> ArtistOrder {
    use BridgeArtistSortField::{AlbumCount, Name};
    use BridgeSortDirection::{Ascending, Descending};
    let criteria = stacked(sort.iter().map(|criterion| (criterion.field, criterion.direction)));
    let names = |direction| match direction {
        Ascending => ArtistNames::Ascending,
        Descending => ArtistNames::Descending,
    };
    let counts = |direction| match direction {
        Ascending => ArtistCounts::Ascending,
        Descending => ArtistCounts::Descending,
    };
    match criteria.as_slice() {
        [] => ArtistOrder::Name { sort: ArtistNames::Ascending, by_albums: 0 },
        [(Name, way), rest @ ..] => ArtistOrder::Name {
            sort: names(*way),
            by_albums: rest.first().map_or(0, |(_, way)| count_sign(*way)),
        },
        [(AlbumCount, way), (Name, Descending), ..] => {
            ArtistOrder::AlbumsNameBack { sort: counts(*way) }
        }
        [(AlbumCount, way), ..] => ArtistOrder::Albums { sort: counts(*way) },
    }
}

// The artist list's rows from its top or from a key on, at most `:limit` of
// them, in each order. The order's first term is returned ahead of the row, so
// coven reruns a full window only for a write at or before its last row. From
// the top by name, `unlikely`, true of each row, and `+` make SQLite read the
// index of the order; it otherwise reads the whole list by id and sorts it.
coven::read!(
    ArtistTopByName(
        sort: crate::reads::artist_list::list::ArtistNames,
        by_albums: i64,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           :by_albums * listing.album_count AS order_2,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE unlikely(listing.{sort} IS NOT NULL)
    ORDER BY listing.{sort},
             :by_albums * listing.album_count,
             +listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistWindowByName(
        sort: crate::reads::artist_list::list::ArtistNames,
        by_albums: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           :by_albums * listing.album_count AS order_2,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort},
           :by_albums * listing.album_count,
           listing.person_id)
          >= (:key_1, :key_2, :key_id)
    ORDER BY listing.{sort},
             :by_albums * listing.album_count,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistTopByAlbums(
        sort: crate::reads::artist_list::list::ArtistCounts,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.name_sort_key AS order_2,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.{sort},
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistWindowByAlbums(
        sort: crate::reads::artist_list::list::ArtistCounts,
        key_1: SortValue,
        key_2: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.name_sort_key AS order_2,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort},
           listing.name_sort_key,
           listing.person_id)
          >= (:key_1, :key_2, :key_id)
    ORDER BY listing.{sort},
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistTopByAlbumsNameBack(
        sort: crate::reads::artist_list::list::ArtistCounts,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.sort_name_back AS order_2,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.{sort},
             listing.sort_name_back,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistWindowByAlbumsNameBack(
        sort: crate::reads::artist_list::list::ArtistCounts,
        key_1: SortValue,
        key_2: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.sort_name_back AS order_2,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort},
           listing.sort_name_back,
           listing.person_id)
          >= (:key_1, :key_2, :key_id)
    ORDER BY listing.{sort},
             listing.sort_name_back,
             listing.person_id
    LIMIT :limit
"#
);

// How many artists come before a key in each order.
coven::read!(
    ArtistBeforeByName(
        sort: crate::reads::artist_list::list::ArtistNames,
        by_albums: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} < :key_1)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} = :key_1
              AND (:by_albums * listing.album_count,
                   listing.person_id)
                  < (:key_2, :key_id)) AS entries
"#
);

coven::read!(
    ArtistBeforeByAlbums(
        sort: crate::reads::artist_list::list::ArtistCounts,
        key_1: SortValue,
        key_2: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} < :key_1)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.name_sort_key < :key_2)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.name_sort_key = :key_2
              AND listing.person_id < :key_id) AS entries
"#
);

coven::read!(
    ArtistBeforeByAlbumsNameBack(
        sort: crate::reads::artist_list::list::ArtistCounts,
        key_1: SortValue,
        key_2: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} < :key_1)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.sort_name_back < :key_2)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.sort_name_back = :key_2
              AND listing.person_id < :key_id) AS entries
"#
);

// The key of the artist at a place in each order, or of the last one. The
// place is found in the order's index, among the rows as their index columns
// and id order them; rows that tie on those columns then go as the order has
// them.
coven::read!(
    ArtistKeyAtByName(
        sort: crate::reads::artist_list::list::ArtistNames,
        by_albums: i64,
        index: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.person_id
        FROM @bae_views::fragments::ArtistListing AS placed
        ORDER BY placed.{sort}, placed.person_id
        LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS counted) - 1))
    SELECT listing.{sort} AS order_1,
           :by_albums * listing.album_count AS order_2,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    WHERE listing.{sort} >= (SELECT start.term FROM start)
    ORDER BY listing.{sort},
             :by_albums * listing.album_count,
             listing.person_id
    LIMIT 1 OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ArtistListing AS tied ON tied.{sort} = start.term AND tied.person_id < start.person_id)
"#
);

coven::read!(
    ArtistKeyAtByAlbums(
        sort: crate::reads::artist_list::list::ArtistCounts,
        index: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.name_sort_key AS order_2,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    ORDER BY listing.{sort},
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS counted) - 1)
"#
);

coven::read!(
    ArtistKeyAtByAlbumsNameBack(
        sort: crate::reads::artist_list::list::ArtistCounts,
        index: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.sort_name_back AS order_2,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    ORDER BY listing.{sort},
             listing.sort_name_back,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS counted) - 1)
"#
);

// How many artists the list has.
coven::read!(
    ArtistListLength { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ArtistListing AS listing
"#
);

/// The artist list's `window` under `sort`, each row with its key.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn artist_window_on(
    sql: &ReadContext<'_>,
    sort: &ArtistOrder,
    window: &ListWindow,
) -> Result<WindowRead<BridgeArtistSummary>, DbError> {
    artist_window_of(window, sql.reads(&artist_window_read(sort, window)?)?)
}

/// The artist list's `window` from what its read returned.
pub(crate) fn artist_window_of(
    window: &ListWindow,
    read: RowsWithStart<Keyed<ArtistRow>>,
) -> Result<WindowRead<BridgeArtistSummary>, DbError> {
    WindowRead::of(window, read, |(shown, key)| Ok((shown.record()?, key)))
}

/// The read of the artist list's `window` under `sort`: its rows, and how many
/// artists come before its key.
pub(crate) fn artist_window_read(
    sort: &ArtistOrder,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<Keyed<ArtistRow>>>, DbError> {
    let rows = artist_rows_read(*sort, window)?;
    window_with_start(window, rows, |key| artists_before_read(sort, key))
}

/// The read of the artist list's rows in `window` under `sort`, each row with
/// its key. A window from the top reads from the order's first row, and one
/// from a key from the key's row.
fn artist_rows_read(
    sort: ArtistOrder,
    window: &ListWindow,
) -> Result<coven::ReadAs<Keyed<ArtistRow>>, DbError> {
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr, [$($term:ident),+]) => {
            coven::ReadAs::new($statement, |row| {
                let key = row_key([$(row.$term),+], row.order_id);
                (row.shown, key)
            })
        };
    }
    let Some(from) = &window.from else {
        return Ok(match sort {
            ArtistOrder::Name { sort, by_albums } => {
                rows!(ArtistTopByNameParams { sort, by_albums, limit }, [order_1, order_2])
            }
            ArtistOrder::Albums { sort } => {
                rows!(ArtistTopByAlbumsParams { sort, limit }, [order_1, order_2])
            }
            ArtistOrder::AlbumsNameBack { sort } => {
                rows!(ArtistTopByAlbumsNameBackParams { sort, limit }, [order_1, order_2])
            }
        });
    };
    Ok(match sort {
        ArtistOrder::Name { sort, by_albums } => {
            let ([key_1, key_2], key_id) = row_key_values(from)?;
            rows!(
                ArtistWindowByNameParams { sort, by_albums, key_1, key_2, key_id, limit },
                [order_1, order_2]
            )
        }
        ArtistOrder::Albums { sort } => {
            let ([key_1, key_2], key_id) = row_key_values(from)?;
            rows!(
                ArtistWindowByAlbumsParams { sort, key_1, key_2, key_id, limit },
                [order_1, order_2]
            )
        }
        ArtistOrder::AlbumsNameBack { sort } => {
            let ([key_1, key_2], key_id) = row_key_values(from)?;
            rows!(
                ArtistWindowByAlbumsNameBackParams { sort, key_1, key_2, key_id, limit },
                [order_1, order_2]
            )
        }
    })
}

/// How many artists come before the row at `at` under `sort`.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn artists_before_on(
    sql: &ReadContext<'_>,
    sort: &ArtistOrder,
    at: &OrderKey,
) -> Result<u64, DbError> {
    bae_store::exactly_one::<coven::ReadAs<u64>, _>(sql.reads(&artists_before_read(sort, at)?)?)
}

/// The read of how many artists come before the row at `at` under `sort`.
pub(crate) fn artists_before_read(
    sort: &ArtistOrder,
    at: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    Ok(match *sort {
        ArtistOrder::Name { sort, by_albums } => {
            let ([key_1, key_2], key_id) = row_key_values(at)?;
            coven::ReadAs::new(
                ArtistBeforeByNameParams { sort, by_albums, key_1, key_2, key_id },
                |row| row.entries,
            )
        }
        ArtistOrder::Albums { sort } => {
            let ([key_1, key_2], key_id) = row_key_values(at)?;
            coven::ReadAs::new(ArtistBeforeByAlbumsParams { sort, key_1, key_2, key_id }, |row| {
                row.entries
            })
        }
        ArtistOrder::AlbumsNameBack { sort } => {
            let ([key_1, key_2], key_id) = row_key_values(at)?;
            coven::ReadAs::new(
                ArtistBeforeByAlbumsNameBackParams { sort, key_1, key_2, key_id },
                |row| row.entries,
            )
        }
    })
}

/// The key of the artist at `position` under `sort`, or of the last one.
pub(crate) fn artist_key_at_on(
    sql: &ReadContext<'_>,
    sort: &ArtistOrder,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let index = sql_bound(position);
    Ok(match *sort {
        ArtistOrder::Name { sort, by_albums } => {
            statement_optional(sql, &ArtistKeyAtByNameParams { sort, by_albums, index })?
                .map(|row| row_key([row.order_1, row.order_2], row.order_id))
        }
        ArtistOrder::Albums { sort } => {
            statement_optional(sql, &ArtistKeyAtByAlbumsParams { sort, index })?
                .map(|row| row_key([row.order_1, row.order_2], row.order_id))
        }
        ArtistOrder::AlbumsNameBack { sort } => {
            statement_optional(sql, &ArtistKeyAtByAlbumsNameBackParams { sort, index })?
                .map(|row| row_key([row.order_1, row.order_2], row.order_id))
        }
    })
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
