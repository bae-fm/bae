//! A list's items in its order, as the compiled fragments and reads that find
//! them: which rows a request's list shows, the order each of its sorts runs
//! them in, the place of each and the number of items before a key.
//!
//! The list is a join of the rows that others sort under (`u`: a group's
//! header, and each row in no group) with the rows sorting under each
//! (`unit_entry`). An order sorts by terms of `u`, which a group's header and
//! members therefore hold alike, so they sort together, and then by terms of
//! the row itself, the header first. Every term is a column that is never
//! NULL, and an order's terms all run the same way, so a row comparison
//! against a key reads what follows it or comes before it. Each order has two
//! indexes, one for each side of the join, so SQLite reads the list in its
//! order with no sort. A folded group's join reads its header alone: the bound
//! on the first of the row's own terms keeps the header, the one row of its
//! unit the bound holds, so no read passes a folded group's members. Only
//! Found has groups. Done lists first the releases with files in coven's
//! upload queue, the first queued first.
//!
//! An order's SQL names its own columns, so each order has its own fragment of
//! the list's items and its own statement for each read that binds a key, and
//! Rust picks one by the request. A read that numbers the items spreads
//! [`ShownReleases`], whose arms name the four orders. A window (`window_reads`)
//! joins the placement itself, since coven narrows a window's reruns only when
//! the statement that has its ORDER BY and LIMIT is the join.

use super::*;
use crate::ImportListOrder;
use bae_store::list_windows::{OrderKey, SortValue};

// Whether the list shows none of the members of the group of the placement
// row: its folds fold the group, and it is not the group of the candidate at
// `opened`, which a reveal shows open whatever the folds say.
coven::fragment!(
    Shut(folds_only: bool, folded: String, opened: Option<bae_import_base::CandidateKey>)
        on import_list_placement { shut: sql },
    r#"
    SELECT @crate::row_fragments::Folded(
               folds_only: :folds_only, folded: :folded, parent: unit)
           AND NOT EXISTS (
               SELECT 1 FROM import_list_placement AS revealed
               WHERE revealed.key = :opened AND revealed.item = 'candidate'
                 AND revealed.watched_folder_path = unit.watched_folder_path
                 AND revealed.group_folder = unit.group_folder) AS shut
    FROM import_list_placement AS unit
    WHERE unit.entry = @parent.entry
"#
);

// The items of the list newest first, each with its key.
coven::fragment!(
    NewestFirstItems(
        tab: Option<String>,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only: bool,
        folded: String,
        opened: Option<bae_import_base::CandidateKey>,
    ) {
        order_key_0: sql,
        order_key_1: sql,
        order_key_2: sql,
        order_key_3: sql,
        order_key_4: sql,
        order_key_5: sql,
        order_key_6: sql,
        order_key_7: sql,
        order_key_8: sql,
        order_key_9: sql,
        order_key_10: sql,
        order_key_11: sql,
        order_key_12: sql,
        order_key_13: sql,
        item_kind: sql,
        item_key: sql
    },
    r#"
    SELECT u.sort_queued AS order_key_0, u.sort_queue AS order_key_1,
        u.sort_undated AS order_key_2, u.sort_newest AS order_key_3,
        u.root_position AS order_key_4, u.watched_folder_path AS order_key_5,
        u.path_text AS order_key_6, u.entry AS order_key_7,
        w.sort_member AS order_key_8, w.sort_undated AS order_key_9,
        w.sort_newest AS order_key_10, w.path_text AS order_key_11,
        w.key AS order_key_12, w.entry AS order_key_13,
        w.item AS item_kind, w.key AS item_key
    FROM import_list_placement AS u
    CROSS JOIN import_list_placement AS w
        ON w.unit_entry = u.entry
       AND w.sort_member <= CASE WHEN u.item = 'group' AND @crate::list_items::Shut(
              folds_only: :folds_only, folded: :folded, opened: :opened, parent: u)
              THEN 0 ELSE 1 END
    WHERE u.tab = COALESCE(:tab, (
              SELECT shown.tab FROM import_list_placement AS shown
              WHERE shown.key = :opened AND shown.item = 'candidate'))
      AND u.unit_entry = u.entry
      AND @crate::row_fragments::Kept(
          filter: :filter, filter_text: :filter_text, parent: w)
"#
);

// The items of the list oldest first, each with its key.
coven::fragment!(
    OldestFirstItems(
        tab: Option<String>,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only: bool,
        folded: String,
        opened: Option<bae_import_base::CandidateKey>,
    ) {
        order_key_0: sql,
        order_key_1: sql,
        order_key_2: sql,
        order_key_3: sql,
        order_key_4: sql,
        order_key_5: sql,
        order_key_6: sql,
        order_key_7: sql,
        order_key_8: sql,
        order_key_9: sql,
        order_key_10: sql,
        order_key_11: sql,
        order_key_12: sql,
        order_key_13: sql,
        item_kind: sql,
        item_key: sql
    },
    r#"
    SELECT u.sort_queued AS order_key_0, u.sort_queue AS order_key_1,
        u.sort_undated AS order_key_2, u.sort_oldest AS order_key_3,
        u.root_position AS order_key_4, u.watched_folder_path AS order_key_5,
        u.path_text AS order_key_6, u.entry AS order_key_7,
        w.sort_member AS order_key_8, w.sort_undated AS order_key_9,
        w.sort_oldest AS order_key_10, w.path_text AS order_key_11,
        w.key AS order_key_12, w.entry AS order_key_13,
        w.item AS item_kind, w.key AS item_key
    FROM import_list_placement AS u
    CROSS JOIN import_list_placement AS w
        ON w.unit_entry = u.entry
       AND w.sort_member <= CASE WHEN u.item = 'group' AND @crate::list_items::Shut(
              folds_only: :folds_only, folded: :folded, opened: :opened, parent: u)
              THEN 0 ELSE 1 END
    WHERE u.tab = COALESCE(:tab, (
              SELECT shown.tab FROM import_list_placement AS shown
              WHERE shown.key = :opened AND shown.item = 'candidate'))
      AND u.unit_entry = u.entry
      AND @crate::row_fragments::Kept(
          filter: :filter, filter_text: :filter_text, parent: w)
"#
);

// The items of the list by folder, A to Z, each with its key.
coven::fragment!(
    PathAscendingItems(
        tab: Option<String>,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only: bool,
        folded: String,
        opened: Option<bae_import_base::CandidateKey>,
    ) {
        order_key_0: sql,
        order_key_1: sql,
        order_key_2: sql,
        order_key_3: sql,
        order_key_4: sql,
        order_key_5: sql,
        order_key_6: sql,
        order_key_7: sql,
        order_key_8: sql,
        order_key_9: sql,
        item_kind: sql,
        item_key: sql
    },
    r#"
    SELECT u.sort_queued AS order_key_0, u.sort_queue AS order_key_1,
        u.root_position AS order_key_2, u.watched_folder_path AS order_key_3,
        u.path_text AS order_key_4, u.entry AS order_key_5,
        w.sort_member AS order_key_6, w.path_text AS order_key_7, w.key AS order_key_8,
        w.entry AS order_key_9, w.item AS item_kind,
        w.key AS item_key
    FROM import_list_placement AS u
    CROSS JOIN import_list_placement AS w
        ON w.unit_entry = u.entry
       AND w.sort_member <= CASE WHEN u.item = 'group' AND @crate::list_items::Shut(
              folds_only: :folds_only, folded: :folded, opened: :opened, parent: u)
              THEN 0 ELSE 1 END
    WHERE u.tab = COALESCE(:tab, (
              SELECT shown.tab FROM import_list_placement AS shown
              WHERE shown.key = :opened AND shown.item = 'candidate'))
      AND u.unit_entry = u.entry
      AND @crate::row_fragments::Kept(
          filter: :filter, filter_text: :filter_text, parent: w)
"#
);

// The items of the list by folder, Z to A, each with its key.
coven::fragment!(
    PathDescendingItems(
        tab: Option<String>,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only: bool,
        folded: String,
        opened: Option<bae_import_base::CandidateKey>,
    ) {
        order_key_0: sql,
        order_key_1: sql,
        order_key_2: sql,
        order_key_3: sql,
        order_key_4: sql,
        order_key_5: sql,
        order_key_6: sql,
        order_key_7: sql,
        order_key_8: sql,
        order_key_9: sql,
        item_kind: sql,
        item_key: sql
    },
    r#"
    SELECT u.sort_queued_back AS order_key_0, u.sort_queue_back AS order_key_1,
        u.root_position AS order_key_2, u.watched_folder_path AS order_key_3,
        u.path_text AS order_key_4, u.entry AS order_key_5,
        w.sort_header AS order_key_6, w.path_text AS order_key_7, w.key AS order_key_8,
        w.entry AS order_key_9, w.item AS item_kind,
        w.key AS item_key
    FROM import_list_placement AS u
    CROSS JOIN import_list_placement AS w
        ON w.unit_entry = u.entry
       AND w.sort_header >= CASE WHEN u.item = 'group' AND @crate::list_items::Shut(
              folds_only: :folds_only, folded: :folded, opened: :opened, parent: u)
              THEN 1 ELSE 0 END
    WHERE u.tab = COALESCE(:tab, (
              SELECT shown.tab FROM import_list_placement AS shown
              WHERE shown.key = :opened AND shown.item = 'candidate'))
      AND u.unit_entry = u.entry
      AND @crate::row_fragments::Kept(
          filter: :filter, filter_text: :filter_text, parent: w)
"#
);

// The releases a list shows, each with its place among the list's items, which
// count its groups' headers: the list `list_order` names, of which the one
// arm that names it reads a row.
coven::fragment!(
    ShownReleases(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import_base::CandidateKey>
    ) { release_key: sql, release_position: sql },
    r#"
    WITH numbered(item_kind, item_key, position) AS (
        SELECT i.item_kind, i.item_key,
            row_number() OVER (ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7,
                i.order_key_8, i.order_key_9, i.order_key_10, i.order_key_11,
                i.order_key_12, i.order_key_13) - 1
        FROM @crate::list_items::NewestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
        WHERE :list_order = 'newest_first'
        UNION ALL
        SELECT i.item_kind, i.item_key,
            row_number() OVER (ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7,
                i.order_key_8, i.order_key_9, i.order_key_10, i.order_key_11,
                i.order_key_12, i.order_key_13) - 1
        FROM @crate::list_items::OldestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
        WHERE :list_order = 'oldest_first'
        UNION ALL
        SELECT i.item_kind, i.item_key,
            row_number() OVER (ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7,
                i.order_key_8, i.order_key_9) - 1
        FROM @crate::list_items::PathAscendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
        WHERE :list_order = 'path_ascending'
        UNION ALL
        SELECT i.item_kind, i.item_key,
            row_number() OVER (ORDER BY i.order_key_0 DESC, i.order_key_1 DESC, i.order_key_2 DESC,
                i.order_key_3 DESC, i.order_key_4 DESC, i.order_key_5 DESC,
                i.order_key_6 DESC, i.order_key_7 DESC, i.order_key_8 DESC,
                i.order_key_9 DESC) - 1
        FROM @crate::list_items::PathDescendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
        WHERE :list_order = 'path_descending'
    )
    SELECT numbered.item_key AS release_key, numbered.position AS release_position
    FROM numbered
    WHERE numbered.item_kind <> 'group'
"#
);

// The releases whose shown title, or folder name where the row shows that,
// starts with `typed`, ignoring case: every tab's, listed or not.
coven::fragment!(
    ReleasesStarting(typed: String) { release_key: sql },
    r#"
    SELECT placed.key AS release_key
    FROM import_list_placement AS placed
    WHERE placed.item <> 'group'
      AND substr(placed.filter_title, 1, length(bae_fold_case(:typed))) = bae_fold_case(:typed)
"#
);

// How many items of the list newest first sit before the one at a key.
coven::read!(
    NewestFirstPosition(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import_base::CandidateKey>,
        order_key_0: bae_store::list_windows::SortValue,
        order_key_1: bae_store::list_windows::SortValue,
        order_key_2: bae_store::list_windows::SortValue,
        order_key_3: bae_store::list_windows::SortValue,
        order_key_4: bae_store::list_windows::SortValue,
        order_key_5: bae_store::list_windows::SortValue,
        order_key_6: bae_store::list_windows::SortValue,
        order_key_7: bae_store::list_windows::SortValue,
        order_key_8: bae_store::list_windows::SortValue,
        order_key_9: bae_store::list_windows::SortValue,
        order_key_10: bae_store::list_windows::SortValue,
        order_key_11: bae_store::list_windows::SortValue,
        order_key_12: bae_store::list_windows::SortValue,
        order_key_13: bae_store::list_windows::SortValue
    ) { before: u64 },
    r#"
    SELECT count(*) AS before
    FROM @crate::list_items::NewestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
    WHERE (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
          i.order_key_5, i.order_key_6, i.order_key_7)
          <= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4,
              :order_key_5, :order_key_6, :order_key_7)
      AND (i.order_key_8, i.order_key_9, i.order_key_10, i.order_key_11, i.order_key_12,
           i.order_key_13)
          < (
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_8 ELSE 2 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_9 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_10 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_11 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_12 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_13 ELSE 0 END)
"#
);

// How many items of the list oldest first sit before the one at a key.
coven::read!(
    OldestFirstPosition(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import_base::CandidateKey>,
        order_key_0: bae_store::list_windows::SortValue,
        order_key_1: bae_store::list_windows::SortValue,
        order_key_2: bae_store::list_windows::SortValue,
        order_key_3: bae_store::list_windows::SortValue,
        order_key_4: bae_store::list_windows::SortValue,
        order_key_5: bae_store::list_windows::SortValue,
        order_key_6: bae_store::list_windows::SortValue,
        order_key_7: bae_store::list_windows::SortValue,
        order_key_8: bae_store::list_windows::SortValue,
        order_key_9: bae_store::list_windows::SortValue,
        order_key_10: bae_store::list_windows::SortValue,
        order_key_11: bae_store::list_windows::SortValue,
        order_key_12: bae_store::list_windows::SortValue,
        order_key_13: bae_store::list_windows::SortValue
    ) { before: u64 },
    r#"
    SELECT count(*) AS before
    FROM @crate::list_items::OldestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
    WHERE (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
          i.order_key_5, i.order_key_6, i.order_key_7)
          <= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4,
              :order_key_5, :order_key_6, :order_key_7)
      AND (i.order_key_8, i.order_key_9, i.order_key_10, i.order_key_11, i.order_key_12,
           i.order_key_13)
          < (
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_8 ELSE 2 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_9 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_10 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_11 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_12 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5, i.order_key_6, i.order_key_7)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5, :order_key_6, :order_key_7)
             THEN :order_key_13 ELSE 0 END)
"#
);

// How many items of the list by folder, A to Z sit before the one at a key.
coven::read!(
    PathAscendingPosition(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import_base::CandidateKey>,
        order_key_0: bae_store::list_windows::SortValue,
        order_key_1: bae_store::list_windows::SortValue,
        order_key_2: bae_store::list_windows::SortValue,
        order_key_3: bae_store::list_windows::SortValue,
        order_key_4: bae_store::list_windows::SortValue,
        order_key_5: bae_store::list_windows::SortValue,
        order_key_6: bae_store::list_windows::SortValue,
        order_key_7: bae_store::list_windows::SortValue,
        order_key_8: bae_store::list_windows::SortValue,
        order_key_9: bae_store::list_windows::SortValue
    ) { before: u64 },
    r#"
    SELECT count(*) AS before
    FROM @crate::list_items::PathAscendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
    WHERE (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
          i.order_key_5)
          <= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4,
              :order_key_5)
      AND (i.order_key_6, i.order_key_7, i.order_key_8, i.order_key_9)
          < (
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_6 ELSE 2 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_7 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_8 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_9 ELSE 0 END)
"#
);

// How many items of the list by folder, Z to A sit before the one at a key.
coven::read!(
    PathDescendingPosition(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import_base::CandidateKey>,
        order_key_0: bae_store::list_windows::SortValue,
        order_key_1: bae_store::list_windows::SortValue,
        order_key_2: bae_store::list_windows::SortValue,
        order_key_3: bae_store::list_windows::SortValue,
        order_key_4: bae_store::list_windows::SortValue,
        order_key_5: bae_store::list_windows::SortValue,
        order_key_6: bae_store::list_windows::SortValue,
        order_key_7: bae_store::list_windows::SortValue,
        order_key_8: bae_store::list_windows::SortValue,
        order_key_9: bae_store::list_windows::SortValue
    ) { before: u64 },
    r#"
    SELECT count(*) AS before
    FROM @crate::list_items::PathDescendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
    WHERE (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
          i.order_key_5)
          >= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4,
              :order_key_5)
      AND (i.order_key_6, i.order_key_7, i.order_key_8, i.order_key_9)
          > (
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_6 ELSE -1 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_7 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_8 ELSE 0 END,
             CASE WHEN (i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3,
                 i.order_key_4, i.order_key_5)
                 = (:order_key_0, :order_key_1, :order_key_2, :order_key_3,
                    :order_key_4, :order_key_5)
             THEN :order_key_9 ELSE 0 END)
"#
);

/// What one item of the list is, by the placement's `item` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    Candidate,
    Invalid,
    Group,
}

impl Item {
    pub fn of(column: &str) -> Result<Self, DbError> {
        match column {
            "candidate" => Ok(Self::Candidate),
            "invalid" => Ok(Self::Invalid),
            "group" => Ok(Self::Group),
            other => Err(DbError::unreadable("an import list's stored item", other)),
        }
    }
}

/// What every statement over a request's list binds.
#[derive(Debug, Clone)]
pub struct ListBinding {
    pub tab: String,
    /// Found's filter entry, while it narrows the list.
    pub filter: Option<String>,
    pub filter_text: Option<String>,
    /// Whether the folds name the groups folded, rather than those left open.
    pub folds_only: bool,
    /// The groups the folds name, each a JSON array of its watched folder's
    /// path and its folder, as hex of the bytes the placement holds.
    pub folded: String,
}

impl ListBinding {
    pub fn of(request: &ImportListRequest) -> Self {
        let (folds_only, ImportListFolds::Only(named) | ImportListFolds::AllBut(named)) =
            (matches!(request.folds, ImportListFolds::Only(_)), &request.folds);
        let groups: Vec<[String; 2]> = named
            .iter()
            .map(|group| {
                [
                    hex::encode(coven::path_bytes(&group.watched_folder_path)),
                    hex::encode(group.relative_folder.as_bytes()),
                ]
            })
            .collect();
        Self {
            tab: tab_column(request.view.tab).to_string(),
            filter: request.entry().map(|filter| pending_filter_column(filter).to_string()),
            filter_text: request.view.search.as_ref().map(|text| text.as_str().to_string()),
            folds_only,
            folded: serde_json::to_string(&groups).expect("a list of text pairs serializes"),
        }
    }
}

/// The name [`ShownReleases`]'s arm for `order` is picked by.
pub fn order_name(order: ImportListOrder) -> String {
    match order {
        ImportListOrder::NewestFirst => "newest_first",
        ImportListOrder::OldestFirst => "oldest_first",
        ImportListOrder::PathAscending => "path_ascending",
        ImportListOrder::PathDescending => "path_descending",
    }
    .to_string()
}

/// A key column of a row as the value a key holds.
pub(super) trait IntoKeyValue {
    fn into_key_value(self) -> SortValue;
}

impl IntoKeyValue for i64 {
    fn into_key_value(self) -> SortValue {
        SortValue::Integer(self)
    }
}

impl IntoKeyValue for String {
    fn into_key_value(self) -> SortValue {
        SortValue::Text(self)
    }
}

impl IntoKeyValue for Vec<u8> {
    fn into_key_value(self) -> SortValue {
        SortValue::Blob(self)
    }
}

impl<T: IntoKeyValue> IntoKeyValue for Option<T> {
    fn into_key_value(self) -> SortValue {
        self.map_or(SortValue::Null, IntoKeyValue::into_key_value)
    }
}

/// The key a row of a statement holds in its columns `order_key_*`.
macro_rules! key_of {
    ($row:ident, $($column:ident)*) => {
        bae_store::list_windows::OrderKey::new(vec![
            $($crate::list_items::IntoKeyValue::into_key_value($row.$column)),*
        ])
    };
}
pub(super) use key_of;

/// The parameters of a statement that binds a key: the fields given, and the
/// key's values, one for each of the order's terms.
macro_rules! keyed_params {
    ($params:ident { $($field:ident : $value:expr),* $(,)? }, $values:expr, [$($key:ident)*]) => {{
        let [$($key),*] = $values;
        $params { $($field: $value,)* $($key),* }
    }};
}
pub(super) use keyed_params;

/// The values of `key`, one for each of its order's `N` terms. A key with any
/// other number of values is one read under another view, which the list
/// refuses.
pub(super) fn key_values<const N: usize>(key: &OrderKey) -> Result<[SortValue; N], DbError> {
    key.values()
        .to_vec()
        .try_into()
        .map_err(|_values| DbError::unreadable("a key of an import list", format!("{key:?}")))
}

/// The statement counting the items before a key: the read of the list's
/// order, with what it binds.
pub enum PositionStatement {
    NewestFirst(NewestFirstPositionParams),
    OldestFirst(OldestFirstPositionParams),
    PathAscending(PathAscendingPositionParams),
    PathDescending(PathDescendingPositionParams),
}

impl PositionStatement {
    pub fn of(request: &ImportListRequest, key: &OrderKey) -> Result<Self, DbError> {
        let ListBinding { tab, filter, filter_text, folds_only, folded } = ListBinding::of(request);
        let tab = Some(tab);
        macro_rules! bound {
            ($params:ident, [$($key:ident)*]) => {
                keyed_params!(
                    $params {
                        tab: tab,
                        filter: filter,
                        filter_text: filter_text,
                        folds_only: folds_only,
                        folded: folded,
                        opened: None,
                    },
                    key_values(key)?,
                    [$($key)*]
                )
            };
        }
        Ok(match request.view.order {
            ImportListOrder::NewestFirst => Self::NewestFirst(bound!(
                NewestFirstPositionParams,
                [
                    order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
                    order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
                    order_key_10 order_key_11 order_key_12 order_key_13
                ]
            )),
            ImportListOrder::OldestFirst => Self::OldestFirst(bound!(
                OldestFirstPositionParams,
                [
                    order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
                    order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
                    order_key_10 order_key_11 order_key_12 order_key_13
                ]
            )),
            ImportListOrder::PathAscending => Self::PathAscending(bound!(
                PathAscendingPositionParams,
                [
                    order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
                    order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
                ]
            )),
            ImportListOrder::PathDescending => Self::PathDescending(bound!(
                PathDescendingPositionParams,
                [
                    order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
                    order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
                ]
            )),
        })
    }

    /// The read of how many items sit before the statement's key.
    pub fn reads(self) -> coven::ReadAs<u64> {
        match self {
            Self::NewestFirst(params) => coven::ReadAs::new(params, |row| row.before),
            Self::OldestFirst(params) => coven::ReadAs::new(params, |row| row.before),
            Self::PathAscending(params) => coven::ReadAs::new(params, |row| row.before),
            Self::PathDescending(params) => coven::ReadAs::new(params, |row| row.before),
        }
    }
}

#[cfg(test)]
#[path = "list_items_tests.rs"]
pub mod tests;
