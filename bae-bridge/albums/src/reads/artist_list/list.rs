//! The artist list's reads: its windows, pages, positions and jumps under
//! the person's sort of up to 2 criteria, and its length.
//!
//! After the criteria, rows go by name, then id, which tells every two apart.
//! Every term of the order sorts ascending and none is NULL. The first
//! criterion's term is a column: a descending one is generated to sort
//! ascending (`artist.sql`), a count negated, and the name's key written in
//! hex, which sorts ascending in the `descending` collation. Each later place
//! has two terms, one compared by its bytes and one in that collation, each a
//! CASE over `field_N`, which names the Nth criterion's term. The term a
//! place does not use, and both past the sort's last criterion, hold one value
//! in every row. A key is a row's value for each of those terms, its name key
//! and its id. The CASEs write out the generated columns' expressions, because
//! coven narrows an expression over stored columns alone.
//!
//! SQLite fixes the column a statement's index leads with, so each read has
//! one statement for each term the sort can lead with, and a window has two:
//! one that reads from a key, and one with no key that reads from the order's
//! first row, for a window from the list's top. Each statement writes
//! the order over the list table's own columns.
//!
//! A window's live query reads the window's rows and, for a window that starts
//! at a key, counts the rows before the key, and coven reruns both statements
//! for a write that either one reads. What each reads depends on the term the
//! sort leads with. Under an ascending one, each reads its own side of the key,
//! and a full window's rows only up to its last row. coven narrows a WHERE by
//! stored columns alone, so under a descending count, whose column is
//! generated, the rows' statement reads the rows before the window's start too,
//! and the count reads the whole list. Under the name descending, whose
//! generated column is in a collation of its own, coven narrows neither bound,
//! so any write to the list reruns a window's query. No index covers the terms
//! after the first, so SQLite sorts the rows that tie on the first term, and a
//! window reads all of them: few when the sort leads with the name, and every
//! artist with one count when it leads with a count.

use super::*;
use crate::reads::list_sort::{ListSort, ListSortField};
use bae_bridge_shared::reads::person_rows::ArtistRow;
use bae_store::list_windows::{
    key, key_values, sql_bound, window_with_start, RowsWithStart, SortValue, WindowWithStart,
};
use bae_store::statement_optional;

impl ListSortField for BridgeArtistSortField {
    const NAME: Self = Self::Name;

    fn term(self, direction: BridgeSortDirection) -> &'static str {
        match (self, direction) {
            (BridgeArtistSortField::Name, BridgeSortDirection::Ascending) => "name",
            (BridgeArtistSortField::Name, BridgeSortDirection::Descending) => "name_descending",
            (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Ascending) => "albums",
            (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Descending) => {
                "albums_descending"
            }
        }
    }
}

// The artist list's rows from a key on, at most `limit` of them, for each
// first term, each beside its twin that reads from the list's top. Each term is returned ahead of the row, so coven reruns a full
// window only for a write at or before its last row.
coven::read!(
    ArtistWindowByName(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.name_sort_key AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.name_sort_key,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_name, :key_id)
    ORDER BY listing.name_sort_key,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

// The list's first rows, at most `limit` of them, for each first term.
coven::read!(
    ArtistTopByName(
        field_2: Option<String>,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.name_sort_key AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.name_sort_key,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistWindowByNameDescending(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.sort_name_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.sort_name_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_name, :key_id)
    ORDER BY listing.sort_name_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

// [`ArtistWindowByNameDescending`] from the list's top.
coven::read!(
    ArtistTopByNameDescending(
        field_2: Option<String>,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.sort_name_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.sort_name_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistWindowByAlbums(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.album_count AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.album_count,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_name, :key_id)
    ORDER BY listing.album_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

// [`ArtistWindowByAlbums`] from the list's top.
coven::read!(
    ArtistTopByAlbums(
        field_2: Option<String>,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.album_count AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.album_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ArtistWindowByAlbumsDescending(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.sort_albums_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.sort_albums_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_name, :key_id)
    ORDER BY listing.sort_albums_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

// [`ArtistWindowByAlbumsDescending`] from the list's top.
coven::read!(
    ArtistTopByAlbumsDescending(
        field_2: Option<String>,
        limit: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.sort_albums_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.sort_albums_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit
"#
);

// How many artists come before the row at a key, for each first term.
coven::read!(
    ArtistBeforeByName(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ArtistListing AS listing
    WHERE (listing.name_sort_key,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_name, :key_id)
"#
);

coven::read!(
    ArtistBeforeByNameDescending(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ArtistListing AS listing
    WHERE (listing.sort_name_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_name, :key_id)
"#
);

coven::read!(
    ArtistBeforeByAlbums(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ArtistListing AS listing
    WHERE (listing.album_count,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_name, :key_id)
"#
);

coven::read!(
    ArtistBeforeByAlbumsDescending(
        field_2: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ArtistListing AS listing
    WHERE (listing.sort_albums_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_name, :key_id)
"#
);

// The key of the row at the place `index`, or of the last row when the list
// ends before it, for each first term. SQLite reads the offset -1 of an empty
// list as 0, where there is no row.
coven::read!(
    ArtistKeyAtByName(
        field_2: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.name_sort_key AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    ORDER BY listing.name_sort_key,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS counted) - 1)
"#
);

coven::read!(
    ArtistKeyAtByNameDescending(
        field_2: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.sort_name_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    ORDER BY listing.sort_name_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS counted) - 1)
"#
);

coven::read!(
    ArtistKeyAtByAlbums(
        field_2: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.album_count AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    ORDER BY listing.album_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ArtistListing AS counted) - 1)
"#
);

coven::read!(
    ArtistKeyAtByAlbumsDescending(
        field_2: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue
    },
    r#"
    SELECT listing.sort_albums_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ArtistListing AS listing
    ORDER BY listing.sort_albums_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'albums' THEN listing.album_count WHEN 'albums_descending' THEN -listing.album_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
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
    sort: &ListSort<BridgeArtistSortField, 2>,
    window: &ListWindow,
) -> Result<WindowRead<BridgeArtistSummary>, DbError> {
    artist_window_of(window, sql.reads(&artist_window_read(sort, window)?)?)
}

/// The artist list's `window` from what its read returned.
pub(crate) fn artist_window_of(
    window: &ListWindow,
    read: RowsWithStart<bae_store::list_windows::Keyed<ArtistRow>>,
) -> Result<WindowRead<BridgeArtistSummary>, DbError> {
    WindowRead::of(window, read, |(shown, key)| Ok((shown.record()?, key)))
}

/// The read of the artist list's `window` under `sort`: its rows, and how many
/// artists come before its key.
pub(crate) fn artist_window_read(
    sort: &ListSort<BridgeArtistSortField, 2>,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<bae_store::list_windows::Keyed<ArtistRow>>>, DbError> {
    let rows = artist_rows_read(sort, window)?;
    window_with_start(window, rows, |key| artists_before_read(sort, key))
}

/// The read of the artist list's rows in `window` under `sort`, each row with
/// its key. A window from the top reads from the order's first row, and one
/// from a key from the key's row.
fn artist_rows_read(
    sort: &ListSort<BridgeArtistSortField, 2>,
    window: &ListWindow,
) -> Result<coven::ReadAs<bae_store::list_windows::Keyed<ArtistRow>>, DbError> {
    let limit = sql_bound(window.limit);
    let field_2 = sort.later(1);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key =
                    key([row.order_1, row.order_2, row.order_3], row.order_name, row.order_id);
                (row.shown, key)
            })
        };
    }
    let Some(from) = &window.from else {
        return Ok(match sort.first() {
            (BridgeArtistSortField::Name, BridgeSortDirection::Ascending) => {
                rows!(ArtistTopByNameParams { field_2, limit })
            }
            (BridgeArtistSortField::Name, BridgeSortDirection::Descending) => {
                rows!(ArtistTopByNameDescendingParams { field_2, limit })
            }
            (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Ascending) => {
                rows!(ArtistTopByAlbumsParams { field_2, limit })
            }
            (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Descending) => {
                rows!(ArtistTopByAlbumsDescendingParams { field_2, limit })
            }
        });
    };
    let ([key_1, key_2, key_3], key_name, key_id) = key_values(from)?;
    macro_rules! from_key {
        ($params:ident) => {
            rows!($params { field_2, key_1, key_2, key_3, key_name, key_id, limit })
        };
    }
    Ok(match sort.first() {
        (BridgeArtistSortField::Name, BridgeSortDirection::Ascending) => {
            from_key!(ArtistWindowByNameParams)
        }
        (BridgeArtistSortField::Name, BridgeSortDirection::Descending) => {
            from_key!(ArtistWindowByNameDescendingParams)
        }
        (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Ascending) => {
            from_key!(ArtistWindowByAlbumsParams)
        }
        (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Descending) => {
            from_key!(ArtistWindowByAlbumsDescendingParams)
        }
    })
}

/// How many artists come before the row at `at` under `sort`.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn artists_before_on(
    sql: &ReadContext<'_>,
    sort: &ListSort<BridgeArtistSortField, 2>,
    at: &OrderKey,
) -> Result<u64, DbError> {
    bae_store::exactly_one::<coven::ReadAs<u64>, _>(sql.reads(&artists_before_read(sort, at)?)?)
}

/// The read of how many artists come before the row at `at` under `sort`.
pub(crate) fn artists_before_read(
    sort: &ListSort<BridgeArtistSortField, 2>,
    at: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    let ([key_1, key_2, key_3], key_name, key_id) = key_values(at)?;
    macro_rules! entries {
        ($params:ident) => {{
            let statement =
                $params { field_2: sort.later(1), key_1, key_2, key_3, key_name, key_id };
            coven::ReadAs::new(statement, |row| row.entries)
        }};
    }
    Ok(match sort.first() {
        (BridgeArtistSortField::Name, BridgeSortDirection::Ascending) => {
            entries!(ArtistBeforeByNameParams)
        }
        (BridgeArtistSortField::Name, BridgeSortDirection::Descending) => {
            entries!(ArtistBeforeByNameDescendingParams)
        }
        (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Ascending) => {
            entries!(ArtistBeforeByAlbumsParams)
        }
        (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Descending) => {
            entries!(ArtistBeforeByAlbumsDescendingParams)
        }
    })
}

/// The key of the artist at `position` under `sort`, or of the last one.
pub(crate) fn artist_key_at_on(
    sql: &ReadContext<'_>,
    sort: &ListSort<BridgeArtistSortField, 2>,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let index = sql_bound(position);
    macro_rules! key_at {
        ($params:ident) => {{
            let statement = $params { field_2: sort.later(1), index };
            statement_optional(sql, &statement)?.map(|row| {
                key([row.order_1, row.order_2, row.order_3], row.order_name, row.order_id)
            })
        }};
    }
    Ok(match sort.first() {
        (BridgeArtistSortField::Name, BridgeSortDirection::Ascending) => {
            key_at!(ArtistKeyAtByNameParams)
        }
        (BridgeArtistSortField::Name, BridgeSortDirection::Descending) => {
            key_at!(ArtistKeyAtByNameDescendingParams)
        }
        (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Ascending) => {
            key_at!(ArtistKeyAtByAlbumsParams)
        }
        (BridgeArtistSortField::AlbumCount, BridgeSortDirection::Descending) => {
            key_at!(ArtistKeyAtByAlbumsDescendingParams)
        }
    })
}

/// The artist list's sort as its statements bind it.
pub(crate) fn artist_sort(
    sort: &[BridgeArtistSortCriterion],
) -> ListSort<BridgeArtistSortField, 2> {
    ListSort::of(sort.iter().map(|criterion| (criterion.field, criterion.direction)))
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
