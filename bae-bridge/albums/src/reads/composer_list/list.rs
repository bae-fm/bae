//! The composer list's reads: its windows, pages, positions and jumps under
//! the person's sort of up to 3 criteria, and its length.
//!
//! After the criteria, rows go by name, then id, which tells every two apart.
//! Every term of the order sorts ascending and none is NULL. The first
//! criterion's term is a column: a descending one is generated to sort
//! ascending (`composer.sql`), a count negated, and the name's key written in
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
//! one that reads from a key (`window_reads`), and one with no key that reads
//! from the order's first row, for a window from the list's top
//! (`top_reads`). Each statement writes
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
//! composer with one count when it leads with a count.

use super::top_reads::{
    ComposerTopByNameDescendingParams, ComposerTopByNameParams,
    ComposerTopByReleasesDescendingParams, ComposerTopByReleasesParams,
    ComposerTopByWorksDescendingParams, ComposerTopByWorksParams,
};
use super::window_reads::{
    ComposerWindowByNameDescendingParams, ComposerWindowByNameParams,
    ComposerWindowByReleasesDescendingParams, ComposerWindowByReleasesParams,
    ComposerWindowByWorksDescendingParams, ComposerWindowByWorksParams,
};
use super::*;
use crate::reads::list_sort::{ListSort, ListSortField};
use bae_bridge_shared::reads::person_rows::ComposerRow;
use bae_store::list_windows::{
    key, key_values, sql_bound, window_with_start, RowsWithStart, SortValue, WindowWithStart,
};
use bae_store::statement_optional;

impl ListSortField for BridgeComposerSortField {
    const NAME: Self = Self::Name;

    fn term(self, direction: BridgeSortDirection) -> &'static str {
        match (self, direction) {
            (BridgeComposerSortField::Name, BridgeSortDirection::Ascending) => "name",
            (BridgeComposerSortField::Name, BridgeSortDirection::Descending) => "name_descending",
            (BridgeComposerSortField::WorkCount, BridgeSortDirection::Ascending) => "works",
            (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending) => {
                "works_descending"
            }
            (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending) => {
                "releases"
            }
            (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Descending) => {
                "releases_descending"
            }
        }
    }
}

// The composer list's rows at the places from `offset`, at most `limit` of
// them, for each first term.
coven::read!(
    ComposerRowsByName(field_2: Option<String>, field_3: Option<String>, offset: i64, limit: i64),
    r#"
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.name_sort_key,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit OFFSET :offset
"#
);

coven::read!(
    ComposerRowsByNameDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        offset: i64,
        limit: i64,
    ),
    r#"
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.sort_name_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit OFFSET :offset
"#
);

coven::read!(
    ComposerRowsByWorks(field_2: Option<String>, field_3: Option<String>, offset: i64, limit: i64),
    r#"
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.work_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit OFFSET :offset
"#
);

coven::read!(
    ComposerRowsByWorksDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        offset: i64,
        limit: i64,
    ),
    r#"
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.sort_works_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit OFFSET :offset
"#
);

coven::read!(
    ComposerRowsByReleases(
        field_2: Option<String>,
        field_3: Option<String>,
        offset: i64,
        limit: i64,
    ),
    r#"
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.linked_release_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit OFFSET :offset
"#
);

coven::read!(
    ComposerRowsByReleasesDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        offset: i64,
        limit: i64,
    ),
    r#"
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.sort_releases_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT :limit OFFSET :offset
"#
);

// How many composers come before the row at a key, for each first term.
coven::read!(
    ComposerBeforeByName(
        field_2: Option<String>,
        field_3: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_4: SortValue,
        key_5: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.name_sort_key,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_4, :key_5, :key_name, :key_id)
"#
);

coven::read!(
    ComposerBeforeByNameDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_4: SortValue,
        key_5: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.sort_name_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_4, :key_5, :key_name, :key_id)
"#
);

coven::read!(
    ComposerBeforeByWorks(
        field_2: Option<String>,
        field_3: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_4: SortValue,
        key_5: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.work_count,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_4, :key_5, :key_name, :key_id)
"#
);

coven::read!(
    ComposerBeforeByWorksDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_4: SortValue,
        key_5: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.sort_works_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_4, :key_5, :key_name, :key_id)
"#
);

coven::read!(
    ComposerBeforeByReleases(
        field_2: Option<String>,
        field_3: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_4: SortValue,
        key_5: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.linked_release_count,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_4, :key_5, :key_name, :key_id)
"#
);

coven::read!(
    ComposerBeforeByReleasesDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_4: SortValue,
        key_5: SortValue,
        key_name: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.sort_releases_back,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
           listing.name_sort_key,
           listing.person_id)
          < (:key_1, :key_2, :key_3, :key_4, :key_5, :key_name, :key_id)
"#
);

// The key of the row at the place `index`, or of the last row when the list
// ends before it, for each first term. SQLite reads the offset -1 of an empty
// list as 0, where there is no row.
coven::read!(
    ComposerKeyAtByName(
        field_2: Option<String>,
        field_3: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_4: SortValue,
        order_5: SortValue
    },
    r#"
    SELECT listing.name_sort_key AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_4,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_5,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    ORDER BY listing.name_sort_key,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1)
"#
);

coven::read!(
    ComposerKeyAtByNameDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_4: SortValue,
        order_5: SortValue
    },
    r#"
    SELECT listing.sort_name_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_4,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_5,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    ORDER BY listing.sort_name_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1)
"#
);

coven::read!(
    ComposerKeyAtByWorks(
        field_2: Option<String>,
        field_3: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_4: SortValue,
        order_5: SortValue
    },
    r#"
    SELECT listing.work_count AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_4,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_5,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    ORDER BY listing.work_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1)
"#
);

coven::read!(
    ComposerKeyAtByWorksDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_4: SortValue,
        order_5: SortValue
    },
    r#"
    SELECT listing.sort_works_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_4,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_5,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    ORDER BY listing.sort_works_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1)
"#
);

coven::read!(
    ComposerKeyAtByReleases(
        field_2: Option<String>,
        field_3: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_4: SortValue,
        order_5: SortValue
    },
    r#"
    SELECT listing.linked_release_count AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_4,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_5,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    ORDER BY listing.linked_release_count,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1)
"#
);

coven::read!(
    ComposerKeyAtByReleasesDescending(
        field_2: Option<String>,
        field_3: Option<String>,
        index: i64
    ) {
        order_name: Vec<u8>,
        order_id: String,
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_4: SortValue,
        order_5: SortValue
    },
    r#"
    SELECT listing.sort_releases_back AS order_1,
           CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_2,
           CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_3,
           CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END AS order_4,
           CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END AS order_5,
           listing.name_sort_key AS order_name,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    ORDER BY listing.sort_releases_back,
             CASE :field_2 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_2 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             CASE :field_3 WHEN 'name' THEN listing.name_sort_key WHEN 'works' THEN listing.work_count WHEN 'works_descending' THEN -listing.work_count WHEN 'releases' THEN listing.linked_release_count WHEN 'releases_descending' THEN -listing.linked_release_count ELSE 0 END,
             CASE :field_3 WHEN 'name_descending' THEN hex(listing.name_sort_key) ELSE '' END COLLATE descending,
             listing.name_sort_key,
             listing.person_id
    LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1)
"#
);

// How many composers the list has.
coven::read!(
    ComposerListLength { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
"#
);

/// The composer list's `window` under `sort`, each row with its key.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn composer_window_on(
    sql: &ReadContext<'_>,
    sort: &ListSort<BridgeComposerSortField, 3>,
    window: &ListWindow,
) -> Result<WindowRead<BridgeComposerSummary>, DbError> {
    composer_window_of(window, sql.reads(&composer_window_read(sort, window)?)?)
}

/// The composer list's `window` from what its read returned.
pub(crate) fn composer_window_of(
    window: &ListWindow,
    read: RowsWithStart<bae_store::list_windows::Keyed<ComposerRow>>,
) -> Result<WindowRead<BridgeComposerSummary>, DbError> {
    WindowRead::of(window, read, |(shown, key)| Ok((shown.record()?, key)))
}

/// The read of the composer list's `window` under `sort`: its rows, and how
/// many composers come before its key.
pub(crate) fn composer_window_read(
    sort: &ListSort<BridgeComposerSortField, 3>,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<bae_store::list_windows::Keyed<ComposerRow>>>, DbError> {
    let rows = composer_rows_read(sort, window)?;
    window_with_start(window, rows, |key| composers_before_read(sort, key))
}

/// The read of the composer list's rows in `window` under `sort`, each row
/// with its key.
fn composer_rows_read(
    sort: &ListSort<BridgeComposerSortField, 3>,
    window: &ListWindow,
) -> Result<coven::ReadAs<bae_store::list_windows::Keyed<ComposerRow>>, DbError> {
    let (field_2, field_3) = (sort.later(1), sort.later(2));
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key = key(
                    [row.order_1, row.order_2, row.order_3, row.order_4, row.order_5],
                    row.order_name,
                    row.order_id,
                );
                (row.shown, key)
            })
        };
    }
    // A window from the top reads from the order's first row, and one from a
    // key from the key's row.
    let Some(from) = &window.from else {
        macro_rules! top {
            ($params:ident) => {
                rows!($params { field_2, field_3, limit })
            };
        }
        return Ok(match sort.first() {
            (BridgeComposerSortField::Name, BridgeSortDirection::Ascending) => {
                top!(ComposerTopByNameParams)
            }
            (BridgeComposerSortField::Name, BridgeSortDirection::Descending) => {
                top!(ComposerTopByNameDescendingParams)
            }
            (BridgeComposerSortField::WorkCount, BridgeSortDirection::Ascending) => {
                top!(ComposerTopByWorksParams)
            }
            (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending) => {
                top!(ComposerTopByWorksDescendingParams)
            }
            (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending) => {
                top!(ComposerTopByReleasesParams)
            }
            (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Descending) => {
                top!(ComposerTopByReleasesDescendingParams)
            }
        });
    };
    let ([key_1, key_2, key_3, key_4, key_5], key_name, key_id) = key_values(from)?;
    macro_rules! from_key {
        ($params:ident) => {
            rows!($params {
                field_2,
                field_3,
                key_1,
                key_2,
                key_3,
                key_4,
                key_5,
                key_name,
                key_id,
                limit
            })
        };
    }
    Ok(match sort.first() {
        (BridgeComposerSortField::Name, BridgeSortDirection::Ascending) => {
            from_key!(ComposerWindowByNameParams)
        }
        (BridgeComposerSortField::Name, BridgeSortDirection::Descending) => {
            from_key!(ComposerWindowByNameDescendingParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Ascending) => {
            from_key!(ComposerWindowByWorksParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending) => {
            from_key!(ComposerWindowByWorksDescendingParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending) => {
            from_key!(ComposerWindowByReleasesParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Descending) => {
            from_key!(ComposerWindowByReleasesDescendingParams)
        }
    })
}

/// The composer list's rows at `page`'s places under `sort`.
#[cfg(test)]
pub(crate) fn composer_page_on(
    sql: &ReadContext<'_>,
    sort: &ListSort<BridgeComposerSortField, 3>,
    page: ListPage,
) -> Result<Vec<BridgeComposerSummary>, DbError> {
    let rows = sql.reads(&composer_page_read(sort, page))?;
    Ok(rows.into_iter().map(ComposerRow::record).collect::<Result<_, _>>()?)
}

/// The read of the composer list's rows at `page`'s places under `sort`.
pub(crate) fn composer_page_read(
    sort: &ListSort<BridgeComposerSortField, 3>,
    page: ListPage,
) -> coven::ReadAs<ComposerRow> {
    let (offset, limit) = (sql_bound(page.offset), sql_bound(page.limit));
    macro_rules! rows {
        ($params:ident) => {{
            let statement =
                $params { field_2: sort.later(1), field_3: sort.later(2), offset, limit };
            coven::ReadAs::new(statement, |row| row.shown)
        }};
    }
    match sort.first() {
        (BridgeComposerSortField::Name, BridgeSortDirection::Ascending) => {
            rows!(ComposerRowsByNameParams)
        }
        (BridgeComposerSortField::Name, BridgeSortDirection::Descending) => {
            rows!(ComposerRowsByNameDescendingParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Ascending) => {
            rows!(ComposerRowsByWorksParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending) => {
            rows!(ComposerRowsByWorksDescendingParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending) => {
            rows!(ComposerRowsByReleasesParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Descending) => {
            rows!(ComposerRowsByReleasesDescendingParams)
        }
    }
}

/// How many composers come before the row at `at` under `sort`.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn composers_before_on(
    sql: &ReadContext<'_>,
    sort: &ListSort<BridgeComposerSortField, 3>,
    at: &OrderKey,
) -> Result<u64, DbError> {
    bae_store::exactly_one::<coven::ReadAs<u64>, _>(sql.reads(&composers_before_read(sort, at)?)?)
}

/// The read of how many composers come before the row at `at` under `sort`.
pub(crate) fn composers_before_read(
    sort: &ListSort<BridgeComposerSortField, 3>,
    at: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    let ([key_1, key_2, key_3, key_4, key_5], key_name, key_id) = key_values(at)?;
    macro_rules! entries {
        ($params:ident) => {{
            let statement = $params {
                field_2: sort.later(1),
                field_3: sort.later(2),
                key_1,
                key_2,
                key_3,
                key_4,
                key_5,
                key_name,
                key_id,
            };
            coven::ReadAs::new(statement, |row| row.entries)
        }};
    }
    Ok(match sort.first() {
        (BridgeComposerSortField::Name, BridgeSortDirection::Ascending) => {
            entries!(ComposerBeforeByNameParams)
        }
        (BridgeComposerSortField::Name, BridgeSortDirection::Descending) => {
            entries!(ComposerBeforeByNameDescendingParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Ascending) => {
            entries!(ComposerBeforeByWorksParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending) => {
            entries!(ComposerBeforeByWorksDescendingParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending) => {
            entries!(ComposerBeforeByReleasesParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Descending) => {
            entries!(ComposerBeforeByReleasesDescendingParams)
        }
    })
}

/// The key of the composer at `position` under `sort`, or of the last one.
pub(crate) fn composer_key_at_on(
    sql: &ReadContext<'_>,
    sort: &ListSort<BridgeComposerSortField, 3>,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let index = sql_bound(position);
    macro_rules! key_at {
        ($params:ident) => {{
            let statement = $params { field_2: sort.later(1), field_3: sort.later(2), index };
            statement_optional(sql, &statement)?.map(|row| {
                key(
                    [row.order_1, row.order_2, row.order_3, row.order_4, row.order_5],
                    row.order_name,
                    row.order_id,
                )
            })
        }};
    }
    Ok(match sort.first() {
        (BridgeComposerSortField::Name, BridgeSortDirection::Ascending) => {
            key_at!(ComposerKeyAtByNameParams)
        }
        (BridgeComposerSortField::Name, BridgeSortDirection::Descending) => {
            key_at!(ComposerKeyAtByNameDescendingParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Ascending) => {
            key_at!(ComposerKeyAtByWorksParams)
        }
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending) => {
            key_at!(ComposerKeyAtByWorksDescendingParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending) => {
            key_at!(ComposerKeyAtByReleasesParams)
        }
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Descending) => {
            key_at!(ComposerKeyAtByReleasesDescendingParams)
        }
    })
}

/// The composer list's sort as its statements bind it.
pub(crate) fn composer_sort(
    sort: &[BridgeComposerSortCriterion],
) -> ListSort<BridgeComposerSortField, 3> {
    ListSort::of(sort.iter().map(|criterion| (criterion.field, criterion.direction)))
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
