//! What showing the import list under a new request comes to: where it opens,
//! and which selected rows another view or a fold takes out of it.

use super::shown_releases::{position_of, shown_params};
use crate::types::{BridgeImportListOpening, BridgeImportListViewChange};
use bae_import::import_list::list_items::ListBinding;
use bae_import::{CandidateKey, ImportListRequest};
use bae_store::query::to_u64;
use bae_store::{statement_row, statement_rows, DbError};

// Where a list opens for `keys`, a JSON array of release keys in hex: the
// place of the first of them the list shows, none when it shows none; and
// those it doesn't show, in their order.
coven::read!(
    Opening(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>, keys: String
    ) {
        struct Left { key: hex }
        first_position: Option<i64>, left_keys: json<Vec<Left>>
    },
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    ), asked(position, key, at) AS (
        SELECT listed.release_position, unhex(named.value), named.key
        FROM json_each(:keys) AS named
        LEFT JOIN listed ON listed.release_key = unhex(named.value)
    )
    SELECT (SELECT MIN(asked.position) FROM asked) AS first_position,
        (SELECT json_group_array(json_object('key', hex(asked.key)) ORDER BY asked.at)
         FROM asked
         WHERE asked.position IS NULL) AS left_keys
"#
);

// The releases among `keys`, a JSON array of their keys in hex, that a fold
// hid: in the view's tab and kept by its filters, in a group the folds
// `folded` fold shut and the folds `folded_before` did not.
coven::read!(
    HiddenByFolds(
        tab: String,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only_before: bool,
        folded_before: String,
        folds_only: bool,
        folded: String,
        keys: String,
    ),
    r#"
    SELECT p.placed_key AS key
    FROM json_each(:keys) AS asked
    JOIN @bae_import_list::fragments::PlacedReleases AS p ON p.placed_key = unhex(asked.value)
    JOIN @bae_import_list::row_fragments::KeptReleases(
            filter: :filter, filter_text: :filter_text) AS kept
        ON kept.kept_entry = p.placed_entry
    WHERE p.placed_tab = :tab
      AND (p.placed_root, p.placed_group) IN (
          SELECT shut.folded_root, shut.folded_folder
          FROM @bae_import_list::row_fragments::FoldedGroups(
              folds_only: :folds_only, folded: :folded) AS shut)
      AND (p.placed_root, p.placed_group) NOT IN (
          SELECT shut_before.folded_root, shut_before.folded_folder
          FROM @bae_import_list::row_fragments::FoldedGroups(
              folds_only: :folds_only_before, folded: :folded_before) AS shut_before)
"#
);

/// What showing the list `after` in place of the list `before` comes to for
/// the selected `keys`. Another tab, filter or search narrows the list anew:
/// it opens at the first of `keys` it shows, or at its top, and the keys it
/// doesn't show leave the selection. Another order or another fold shows the
/// same view: the list keeps the person's place, at where it shows `top`, the
/// release on top of the list before, and the keys a fold hid leave the
/// selection.
pub(crate) fn view_change(
    sql: &impl bae_store::ReadStatements,
    before: &ImportListRequest,
    after: &ImportListRequest,
    keys: &[CandidateKey],
    top: Option<&CandidateKey>,
) -> Result<BridgeImportListViewChange, DbError> {
    let narrowed_anew = before.view.tab != after.view.tab
        || before.view.search != after.view.search
        || before.entry() != after.entry();
    match narrowed_anew {
        true => opening(sql, after, keys),
        false => {
            let position = match top {
                Some(top) => position_of(sql, after, top)?,
                None => None,
            };
            Ok(BridgeImportListViewChange {
                opening: BridgeImportListOpening::InPlace { position },
                left: hidden_by(sql, before, after, keys)?,
            })
        }
    }
}

/// Where the list `request` shows opens: the position of the first of `keys`
/// it shows, or its top when it shows none; and the keys it doesn't show,
/// which leave the selection.
fn opening(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    keys: &[CandidateKey],
) -> Result<BridgeImportListViewChange, DbError> {
    let params = shown_params!(
        OpeningParams,
        request,
        keys: bae_import::tables::key_hex_list(keys.iter())
    );
    let row = statement_row(sql, &params)?;
    let opening = match row.first_position {
        Some(position) => {
            BridgeImportListOpening::At { position: to_u64(position, "an import list position")? }
        }
        None => BridgeImportListOpening::Top,
    };
    let left = row.left_keys.into_iter().map(|left| left.key).collect();
    Ok(BridgeImportListViewChange { opening, left })
}

/// The keys of `keys` whose rows the list `before` showed and the list
/// `after` doesn't: what a fold hid. The two requests show the same view.
fn hidden_by(
    sql: &impl bae_store::ReadStatements,
    before: &ImportListRequest,
    after: &ImportListRequest,
    keys: &[CandidateKey],
) -> Result<Vec<Vec<u8>>, DbError> {
    let ListBinding { folds_only: folds_only_before, folded: folded_before, .. } =
        ListBinding::of(before);
    let ListBinding { tab, filter, filter_text, folds_only, folded } = ListBinding::of(after);
    let params = HiddenByFoldsParams {
        tab,
        filter,
        filter_text,
        folds_only_before,
        folded_before,
        folds_only,
        folded,
        keys: bae_import::tables::key_hex_list(keys.iter()),
    };
    Ok(statement_rows(sql, &params)?.into_iter().map(|row| row.key).collect())
}

#[cfg(test)]
#[path = "view_change_tests.rs"]
mod tests;
