//! The composer list's places as one compiled read for each kind of order
//! (`super::list`): how many composers come before a key, the key at a place,
//! and the rows from a place on.

use bae_store::list_windows::SortValue;

// How many composers come before a key in each order.
coven::read!(
    ComposerBeforeByName(
        sort: crate::reads::composer_list::list::ComposerNames,
        by_works: i64,
        by_releases: i64,
        then_by_works: i64,
        then_by_releases: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} < :key_1)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} = :key_1
              AND (:by_works * listing.work_count + :by_releases * listing.linked_release_count,
                   :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count,
                   listing.person_id)
                  < (:key_2, :key_3, :key_id)) AS entries
"#
);

coven::read!(
    ComposerBeforeByCount(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} < :key_1)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.name_sort_key < :key_2)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.name_sort_key = :key_2
              AND (:by_works * listing.work_count + :by_releases * listing.linked_release_count,
                   listing.person_id)
                  < (:key_3, :key_id)) AS entries
"#
);

coven::read!(
    ComposerBeforeByCountNameBack(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_id: String
    ) { entries: u64 },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} < :key_1)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.sort_name_back < :key_2)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS listing
            WHERE listing.{sort} = :key_1
              AND listing.sort_name_back = :key_2
              AND (:by_works * listing.work_count + :by_releases * listing.linked_release_count,
                   listing.person_id)
                  < (:key_3, :key_id)) AS entries
"#
);

// The key of the composer at a place in each order, or of the last one. The
// place is found in the order's index, among the rows as their index columns
// and id order them; rows that tie on those columns then go as the order has
// them. `+start.name` has no column's type, because SQLite compares two text
// columns in a row value without the index.
coven::read!(
    ComposerKeyAtByName(
        sort: crate::reads::composer_list::list::ComposerNames,
        by_works: i64,
        by_releases: i64,
        then_by_works: i64,
        then_by_releases: i64,
        index: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.person_id
        FROM @bae_views::fragments::ComposerListing AS placed
        ORDER BY placed.{sort}, placed.person_id
        LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1))
    SELECT listing.{sort} AS order_1,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_2,
           :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE listing.{sort} >= (SELECT start.term FROM start)
    ORDER BY listing.{sort},
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT 1 OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ComposerListing AS tied ON tied.{sort} = start.term AND tied.person_id < start.person_id)
"#
);

coven::read!(
    ComposerKeyAtByCount(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        index: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.name_sort_key AS name, placed.person_id
        FROM @bae_views::fragments::ComposerListing AS placed
        ORDER BY placed.{sort}, placed.name_sort_key, placed.person_id
        LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1))
    SELECT listing.{sort} AS order_1,
           listing.name_sort_key AS order_2,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.{sort}, listing.name_sort_key) >= (SELECT start.term, +start.name FROM start)
    ORDER BY listing.{sort},
             listing.name_sort_key,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT 1 OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ComposerListing AS tied ON tied.{sort} = start.term AND tied.name_sort_key = start.name AND tied.person_id < start.person_id)
"#
);

coven::read!(
    ComposerKeyAtByCountNameBack(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        index: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.sort_name_back AS name, placed.person_id
        FROM @bae_views::fragments::ComposerListing AS placed
        ORDER BY placed.{sort}, placed.sort_name_back, placed.person_id
        LIMIT 1 OFFSET min(:index, (SELECT COUNT(*) FROM @bae_views::fragments::ComposerListing AS counted) - 1))
    SELECT listing.{sort} AS order_1,
           listing.sort_name_back AS order_2,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id
    FROM @bae_views::fragments::ComposerListing AS listing
    WHERE (listing.{sort}, listing.sort_name_back) >= (SELECT start.term, +start.name FROM start)
    ORDER BY listing.{sort},
             listing.sort_name_back,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT 1 OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ComposerListing AS tied ON tied.{sort} = start.term AND tied.sort_name_back = start.name AND tied.person_id < start.person_id)
"#
);

// The composer list's rows from a place in each order on, at most `:limit` of
// them, the place found as a key's is.
coven::read!(
    ComposerRowsByName(
        sort: crate::reads::composer_list::list::ComposerNames,
        by_works: i64,
        by_releases: i64,
        then_by_works: i64,
        then_by_releases: i64,
        offset: i64,
        limit: i64,
    ),
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.person_id
        FROM @bae_views::fragments::ComposerListing AS placed
        ORDER BY placed.{sort}, placed.person_id
        LIMIT 1 OFFSET :offset)
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE listing.{sort} >= (SELECT start.term FROM start)
    ORDER BY listing.{sort},
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ComposerListing AS tied ON tied.{sort} = start.term AND tied.person_id < start.person_id)
"#
);

coven::read!(
    ComposerRowsByCount(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        offset: i64,
        limit: i64,
    ),
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.name_sort_key AS name, placed.person_id
        FROM @bae_views::fragments::ComposerListing AS placed
        ORDER BY placed.{sort}, placed.name_sort_key, placed.person_id
        LIMIT 1 OFFSET :offset)
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort}, listing.name_sort_key) >= (SELECT start.term, +start.name FROM start)
    ORDER BY listing.{sort},
             listing.name_sort_key,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ComposerListing AS tied ON tied.{sort} = start.term AND tied.name_sort_key = start.name AND tied.person_id < start.person_id)
"#
);

coven::read!(
    ComposerRowsByCountNameBack(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        offset: i64,
        limit: i64,
    ),
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.sort_name_back AS name, placed.person_id
        FROM @bae_views::fragments::ComposerListing AS placed
        ORDER BY placed.{sort}, placed.sort_name_back, placed.person_id
        LIMIT 1 OFFSET :offset)
    SELECT shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort}, listing.sort_name_back) >= (SELECT start.term, +start.name FROM start)
    ORDER BY listing.{sort},
             listing.sort_name_back,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::ComposerListing AS tied ON tied.{sort} = start.term AND tied.sort_name_back = start.name AND tied.person_id < start.person_id)
"#
);
