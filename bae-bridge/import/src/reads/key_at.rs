//! The key at a position of the import list: where a jump in the list starts.

use bae_import::import_list::list_items::ListBinding;
use bae_import::{ImportListOrder, ImportListRequest};
use bae_store::list_windows::{sql_bound, OrderKey, SortValue};
use bae_store::{statement_optional, DbError};

// The key of the item of the list newest first at `position`, read by offset, then
// that of its last item: the first row is the one a jump takes.
coven::read!(
    NewestFirstKeyAt(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import::CandidateKey>, position: i64
    ) {
        order_key_0: Option<bae_store::list_windows::SortValue>,
        order_key_1: Option<bae_store::list_windows::SortValue>,
        order_key_2: Option<bae_store::list_windows::SortValue>,
        order_key_3: Option<bae_store::list_windows::SortValue>,
        order_key_4: Option<bae_store::list_windows::SortValue>,
        order_key_5: Option<bae_store::list_windows::SortValue>,
        order_key_6: Option<bae_store::list_windows::SortValue>,
        order_key_7: Option<bae_store::list_windows::SortValue>,
        order_key_8: Option<bae_store::list_windows::SortValue>,
        order_key_9: Option<bae_store::list_windows::SortValue>,
        order_key_10: Option<bae_store::list_windows::SortValue>,
        order_key_11: Option<bae_store::list_windows::SortValue>,
        order_key_12: Option<bae_store::list_windows::SortValue>,
        order_key_13: Option<bae_store::list_windows::SortValue>
    },
    r#"
    SELECT at_position.order_key_0, at_position.order_key_1, at_position.order_key_2, at_position.order_key_3,
        at_position.order_key_4, at_position.order_key_5, at_position.order_key_6, at_position.order_key_7,
        at_position.order_key_8, at_position.order_key_9, at_position.order_key_10, at_position.order_key_11,
        at_position.order_key_12, at_position.order_key_13
    FROM (SELECT i.* FROM @bae_import_list::list_items::NewestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
              i.order_key_5, i.order_key_6, i.order_key_7, i.order_key_8, i.order_key_9,
              i.order_key_10, i.order_key_11, i.order_key_12, i.order_key_13
          LIMIT 1 OFFSET :position) AS at_position
    UNION ALL
    SELECT last.order_key_0, last.order_key_1, last.order_key_2, last.order_key_3,
        last.order_key_4, last.order_key_5, last.order_key_6, last.order_key_7,
        last.order_key_8, last.order_key_9, last.order_key_10, last.order_key_11,
        last.order_key_12, last.order_key_13
    FROM (SELECT i.* FROM @bae_import_list::list_items::NewestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0 DESC, i.order_key_1 DESC, i.order_key_2 DESC,
              i.order_key_3 DESC, i.order_key_4 DESC, i.order_key_5 DESC,
              i.order_key_6 DESC, i.order_key_7 DESC, i.order_key_8 DESC,
              i.order_key_9 DESC, i.order_key_10 DESC, i.order_key_11 DESC,
              i.order_key_12 DESC, i.order_key_13 DESC
          LIMIT 1) AS last
    LIMIT 1
"#
);

// The key of the item of the list oldest first at `position`, read by offset, then
// that of its last item: the first row is the one a jump takes.
coven::read!(
    OldestFirstKeyAt(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import::CandidateKey>, position: i64
    ) {
        order_key_0: Option<bae_store::list_windows::SortValue>,
        order_key_1: Option<bae_store::list_windows::SortValue>,
        order_key_2: Option<bae_store::list_windows::SortValue>,
        order_key_3: Option<bae_store::list_windows::SortValue>,
        order_key_4: Option<bae_store::list_windows::SortValue>,
        order_key_5: Option<bae_store::list_windows::SortValue>,
        order_key_6: Option<bae_store::list_windows::SortValue>,
        order_key_7: Option<bae_store::list_windows::SortValue>,
        order_key_8: Option<bae_store::list_windows::SortValue>,
        order_key_9: Option<bae_store::list_windows::SortValue>,
        order_key_10: Option<bae_store::list_windows::SortValue>,
        order_key_11: Option<bae_store::list_windows::SortValue>,
        order_key_12: Option<bae_store::list_windows::SortValue>,
        order_key_13: Option<bae_store::list_windows::SortValue>
    },
    r#"
    SELECT at_position.order_key_0, at_position.order_key_1, at_position.order_key_2, at_position.order_key_3,
        at_position.order_key_4, at_position.order_key_5, at_position.order_key_6, at_position.order_key_7,
        at_position.order_key_8, at_position.order_key_9, at_position.order_key_10, at_position.order_key_11,
        at_position.order_key_12, at_position.order_key_13
    FROM (SELECT i.* FROM @bae_import_list::list_items::OldestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
              i.order_key_5, i.order_key_6, i.order_key_7, i.order_key_8, i.order_key_9,
              i.order_key_10, i.order_key_11, i.order_key_12, i.order_key_13
          LIMIT 1 OFFSET :position) AS at_position
    UNION ALL
    SELECT last.order_key_0, last.order_key_1, last.order_key_2, last.order_key_3,
        last.order_key_4, last.order_key_5, last.order_key_6, last.order_key_7,
        last.order_key_8, last.order_key_9, last.order_key_10, last.order_key_11,
        last.order_key_12, last.order_key_13
    FROM (SELECT i.* FROM @bae_import_list::list_items::OldestFirstItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0 DESC, i.order_key_1 DESC, i.order_key_2 DESC,
              i.order_key_3 DESC, i.order_key_4 DESC, i.order_key_5 DESC,
              i.order_key_6 DESC, i.order_key_7 DESC, i.order_key_8 DESC,
              i.order_key_9 DESC, i.order_key_10 DESC, i.order_key_11 DESC,
              i.order_key_12 DESC, i.order_key_13 DESC
          LIMIT 1) AS last
    LIMIT 1
"#
);

// The key of the item of the list by folder, A to Z at `position`, read by offset, then
// that of its last item: the first row is the one a jump takes.
coven::read!(
    PathAscendingKeyAt(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import::CandidateKey>, position: i64
    ) {
        order_key_0: Option<bae_store::list_windows::SortValue>,
        order_key_1: Option<bae_store::list_windows::SortValue>,
        order_key_2: Option<bae_store::list_windows::SortValue>,
        order_key_3: Option<bae_store::list_windows::SortValue>,
        order_key_4: Option<bae_store::list_windows::SortValue>,
        order_key_5: Option<bae_store::list_windows::SortValue>,
        order_key_6: Option<bae_store::list_windows::SortValue>,
        order_key_7: Option<bae_store::list_windows::SortValue>,
        order_key_8: Option<bae_store::list_windows::SortValue>,
        order_key_9: Option<bae_store::list_windows::SortValue>
    },
    r#"
    SELECT at_position.order_key_0, at_position.order_key_1, at_position.order_key_2, at_position.order_key_3,
        at_position.order_key_4, at_position.order_key_5, at_position.order_key_6, at_position.order_key_7,
        at_position.order_key_8, at_position.order_key_9
    FROM (SELECT i.* FROM @bae_import_list::list_items::PathAscendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
              i.order_key_5, i.order_key_6, i.order_key_7, i.order_key_8, i.order_key_9
          LIMIT 1 OFFSET :position) AS at_position
    UNION ALL
    SELECT last.order_key_0, last.order_key_1, last.order_key_2, last.order_key_3,
        last.order_key_4, last.order_key_5, last.order_key_6, last.order_key_7,
        last.order_key_8, last.order_key_9
    FROM (SELECT i.* FROM @bae_import_list::list_items::PathAscendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0 DESC, i.order_key_1 DESC, i.order_key_2 DESC,
              i.order_key_3 DESC, i.order_key_4 DESC, i.order_key_5 DESC,
              i.order_key_6 DESC, i.order_key_7 DESC, i.order_key_8 DESC,
              i.order_key_9 DESC
          LIMIT 1) AS last
    LIMIT 1
"#
);

// The key of the item of the list by folder, Z to A at `position`, read by offset, then
// that of its last item: the first row is the one a jump takes.
coven::read!(
    PathDescendingKeyAt(
        tab: Option<String>, filter: Option<String>, filter_text: Option<String>,
        folds_only: bool, folded: String, opened: Option<bae_import::CandidateKey>, position: i64
    ) {
        order_key_0: Option<bae_store::list_windows::SortValue>,
        order_key_1: Option<bae_store::list_windows::SortValue>,
        order_key_2: Option<bae_store::list_windows::SortValue>,
        order_key_3: Option<bae_store::list_windows::SortValue>,
        order_key_4: Option<bae_store::list_windows::SortValue>,
        order_key_5: Option<bae_store::list_windows::SortValue>,
        order_key_6: Option<bae_store::list_windows::SortValue>,
        order_key_7: Option<bae_store::list_windows::SortValue>,
        order_key_8: Option<bae_store::list_windows::SortValue>,
        order_key_9: Option<bae_store::list_windows::SortValue>
    },
    r#"
    SELECT at_position.order_key_0, at_position.order_key_1, at_position.order_key_2, at_position.order_key_3,
        at_position.order_key_4, at_position.order_key_5, at_position.order_key_6, at_position.order_key_7,
        at_position.order_key_8, at_position.order_key_9
    FROM (SELECT i.* FROM @bae_import_list::list_items::PathDescendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0 DESC, i.order_key_1 DESC, i.order_key_2 DESC,
              i.order_key_3 DESC, i.order_key_4 DESC, i.order_key_5 DESC,
              i.order_key_6 DESC, i.order_key_7 DESC, i.order_key_8 DESC,
              i.order_key_9 DESC
          LIMIT 1 OFFSET :position) AS at_position
    UNION ALL
    SELECT last.order_key_0, last.order_key_1, last.order_key_2, last.order_key_3,
        last.order_key_4, last.order_key_5, last.order_key_6, last.order_key_7,
        last.order_key_8, last.order_key_9
    FROM (SELECT i.* FROM @bae_import_list::list_items::PathDescendingItems(
            tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS i
          ORDER BY i.order_key_0, i.order_key_1, i.order_key_2, i.order_key_3, i.order_key_4,
              i.order_key_5, i.order_key_6, i.order_key_7, i.order_key_8, i.order_key_9
          LIMIT 1) AS last
    LIMIT 1
"#
);

/// The key of the item at `position` in the list `request` shows, or of its
/// last item when it ends before it; `None` for a list with no items.
pub(crate) fn key_at(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let ListBinding { tab, filter, filter_text, folds_only, folded } = ListBinding::of(request);
    let tab = Some(tab);
    let position = sql_bound(position);
    macro_rules! first_key {
        ($params:ident, [$($column:ident)*]) => {{
            let params =
                $params { tab, filter, filter_text, folds_only, folded, opened: None, position };
            statement_optional(sql, &params)?
                .map(|row| OrderKey::new(vec![$(SortValue::from(row.$column)),*]))
        }};
    }
    Ok(match request.view.order {
        ImportListOrder::NewestFirst => first_key!(NewestFirstKeyAtParams, [
            order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
            order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
            order_key_10 order_key_11 order_key_12 order_key_13
        ]),
        ImportListOrder::OldestFirst => first_key!(OldestFirstKeyAtParams, [
            order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
            order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
            order_key_10 order_key_11 order_key_12 order_key_13
        ]),
        ImportListOrder::PathAscending => first_key!(PathAscendingKeyAtParams, [
            order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
            order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
        ]),
        ImportListOrder::PathDescending => first_key!(PathDescendingKeyAtParams, [
            order_key_0 order_key_1 order_key_2 order_key_3 order_key_4
            order_key_5 order_key_6 order_key_7 order_key_8 order_key_9
        ]),
    })
}

#[cfg(test)]
#[path = "key_at_tests.rs"]
mod tests;
