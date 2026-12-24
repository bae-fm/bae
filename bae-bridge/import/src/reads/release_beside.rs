//! The release an arrow key picks in the import list.

use bae_import::import_list::list_items::{order_name, ListBinding};
use bae_import::{CandidateKey, ImportListRequest};
use bae_store::query::{to_i64, to_u64};
use bae_store::DbError;

use crate::types::BridgeImportListRelease;

// The release the list shows beside the releases at `keys`, a JSON array of
// keys as hex: the next one past the last of them in the list's order, or the
// one before the first of them when `upward`, and that last or first one itself
// when the list shows none past it. When the list shows none of `keys`, the
// first release at or past the position `top`. No row when there is none.
coven::read!(
    ShownReleaseBeside(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>, keys: String, top: i64, upward: bool
    ) { position: i64, key: bae_import::CandidateKey },
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    ), ends(low, high) AS (
        SELECT MIN(listed.release_position), MAX(listed.release_position)
        FROM json_each(:keys) AS asked
        JOIN listed ON listed.release_key = unhex(asked.value)
    )
    SELECT listed.release_position AS position, listed.release_key AS key
    FROM listed
    CROSS JOIN ends
    WHERE CASE WHEN ends.low IS NULL THEN listed.release_position >= :top
               WHEN :upward THEN listed.release_position <= ends.low
               ELSE listed.release_position >= ends.high END
    ORDER BY ends.low IS NOT NULL
                 AND listed.release_position = iif(:upward, ends.low, ends.high),
             iif(ends.low IS NOT NULL AND :upward,
                 -listed.release_position, listed.release_position)
    LIMIT 1
"#
);

/// The release beside the releases at `keys` in the list `request` shows, going
/// down it, or up it when `upward`. When the list shows none of `keys`, the
/// first release at or past the position `top`.
pub(crate) fn release_beside(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    keys: &[CandidateKey],
    top: u64,
    upward: bool,
) -> Result<Option<BridgeImportListRelease>, DbError> {
    let ListBinding { tab, filter, filter_text, folds_only, folded } = ListBinding::of(request);
    let params = ShownReleaseBesideParams {
        list_order: order_name(request.view.order),
        tab: Some(tab),
        filter,
        filter_text,
        folds_only,
        folded,
        opened: None,
        keys: bae_import::tables::key_hex_list(keys.iter()),
        top: to_i64(top, "an import list position")?,
        upward,
    };
    bae_store::statement_optional(sql, &params)?
        .map(|row| {
            Ok(BridgeImportListRelease {
                candidate_key: row.key.into(),
                position: to_u64(row.position, "an import list position")?,
            })
        })
        .transpose()
}

#[cfg(test)]
#[path = "release_beside_tests.rs"]
mod tests;
