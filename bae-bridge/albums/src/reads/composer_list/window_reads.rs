//! The composer list's windows, from its top and from a key, as one compiled
//! read for each kind of order (`super::list`).

use bae_store::list_windows::SortValue;

// The composer list's rows from its top or from a key on, at most `:limit` of
// them, in each order. The order's first term is returned ahead of the row, so
// coven reruns a full window only for a write at or before its last row. From
// the top by name, `unlikely`, true of each row, and `+` make SQLite read the
// index of the order; it otherwise reads the whole list by id and sorts it.
coven::read!(
    ComposerTopByName(
        sort: crate::reads::composer_list::list::ComposerNames,
        by_works: i64,
        by_releases: i64,
        then_by_works: i64,
        then_by_releases: i64,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_2,
           :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE unlikely(listing.{sort} IS NOT NULL)
    ORDER BY listing.{sort},
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count,
             +listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ComposerWindowByName(
        sort: crate::reads::composer_list::list::ComposerNames,
        by_works: i64,
        by_releases: i64,
        then_by_works: i64,
        then_by_releases: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_2,
           :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort},
           :by_works * listing.work_count + :by_releases * listing.linked_release_count,
           :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_id)
    ORDER BY listing.{sort},
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             :then_by_works * listing.work_count + :then_by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ComposerTopByCount(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.name_sort_key AS order_2,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.{sort},
             listing.name_sort_key,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ComposerWindowByCount(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.name_sort_key AS order_2,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort},
           listing.name_sort_key,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_id)
    ORDER BY listing.{sort},
             listing.name_sort_key,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ComposerTopByCountNameBack(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.sort_name_back AS order_2,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    ORDER BY listing.{sort},
             listing.sort_name_back,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit
"#
);

coven::read!(
    ComposerWindowByCountNameBack(
        sort: crate::reads::composer_list::list::ComposerCounts,
        by_works: i64,
        by_releases: i64,
        key_1: SortValue,
        key_2: SortValue,
        key_3: SortValue,
        key_id: String,
        limit: i64
    ) {
        order_1: SortValue,
        order_2: SortValue,
        order_3: SortValue,
        order_id: String
    },
    r#"
    SELECT listing.{sort} AS order_1,
           listing.sort_name_back AS order_2,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count AS order_3,
           listing.person_id AS order_id,
           shown.*
    FROM @bae_views::fragments::ComposerListing AS listing
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown ON shown.listed_id = listing.person_id
    WHERE (listing.{sort},
           listing.sort_name_back,
           :by_works * listing.work_count + :by_releases * listing.linked_release_count,
           listing.person_id)
          >= (:key_1, :key_2, :key_3, :key_id)
    ORDER BY listing.{sort},
             listing.sort_name_back,
             :by_works * listing.work_count + :by_releases * listing.linked_release_count,
             listing.person_id
    LIMIT :limit
"#
);
