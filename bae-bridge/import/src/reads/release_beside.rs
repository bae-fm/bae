//! The release an arrow key picks in the import list.

use super::shown_releases::shown_params;
use bae_bridge_shared::lists::beside::{sort_beside, BesideRow};
use bae_import::{CandidateKey, ImportListRequest};
use bae_store::query::{to_i64, to_u64};
use bae_store::DbError;

use crate::types::{BridgeImportListExtension, BridgeImportListRelease};

// The release the list shows beside the releases at `keys`, a JSON array of
// keys as hex: the next one past the last of them in the list's order, or the
// one before the first of them when `upward`, and that last or first one itself
// when the list shows none past it. When the list shows none of `keys`, the
// first release at or past the position `top`.
//
// The rows are the releases from the release at `anchor` to the one picked, in
// the list's order, or the one picked alone when the list does not show
// `anchor`. When the list shows `anchor` and the one release at `keys`, and
// that release is outside those rows, its row comes too, marked `left_behind`.
// No rows when there is no release to pick.
coven::read!(
    ShownRangeBeside(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>, keys: String,
        anchor: Option<bae_import::CandidateKey>, top: i64, upward: bool
    ) { position: i64, key: bae_import::CandidateKey, is_picked: bool, left_behind: bool },
    r#"
    WITH listed(release_key, release_position) AS MATERIALIZED (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    ), ends(low, high) AS (
        SELECT MIN(listed.release_position), MAX(listed.release_position)
        FROM json_each(:keys) AS asked
        JOIN listed ON listed.release_key = unhex(asked.value)
    ), picked(position) AS (
        SELECT listed.release_position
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
    ), anchored(position) AS (
        SELECT listed.release_position FROM listed WHERE listed.release_key = :anchor
    ), span(low, high) AS (
        SELECT min(picked.position, coalesce(anchored.position, picked.position)),
               max(picked.position, coalesce(anchored.position, picked.position))
        FROM picked
        LEFT JOIN anchored
    ), behind(position) AS (
        SELECT ends.low
        FROM ends
        CROSS JOIN span
        CROSS JOIN anchored
        WHERE ends.low = ends.high AND ends.low NOT BETWEEN span.low AND span.high
    )
    SELECT listed.release_position AS position, listed.release_key AS key,
           listed.release_position = picked.position AS is_picked,
           listed.release_position IS behind.position AS left_behind
    FROM listed
    CROSS JOIN picked
    CROSS JOIN span
    LEFT JOIN behind
    WHERE listed.release_position BETWEEN span.low AND span.high
       OR listed.release_position = behind.position
    ORDER BY listed.release_position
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
    Ok(extend_beside(sql, request, keys, None, top, upward)?.map(|found| found.release))
}

/// The release [`release_beside`] picks, with the releases from the one at
/// `anchor` to it, or it alone when the list does not show `anchor`, and the
/// release the key leaves behind: the one at `keys`, when `keys` holds one,
/// the list shows it and `anchor`, and it is outside that range.
pub(crate) fn extend_beside(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    keys: &[CandidateKey],
    anchor: Option<CandidateKey>,
    top: u64,
    upward: bool,
) -> Result<Option<BridgeImportListExtension>, DbError> {
    let params = shown_params!(
        ShownRangeBesideParams,
        request,
        keys: bae_import::tables::key_hex_list(keys.iter()),
        anchor: anchor,
        top: to_i64(top, "an import list position")?,
        upward: upward
    );
    let rows = bae_store::statement_rows(sql, &params)?.into_iter().map(|row| BesideRow {
        id: Vec::<u8>::from(row.key),
        position: row.position,
        is_picked: row.is_picked,
        left_behind: row.left_behind,
    });
    let Some(found) = sort_beside(rows) else { return Ok(None) };
    let position = to_u64(found.position, "an import list position")?;
    Ok(Some(BridgeImportListExtension {
        release: BridgeImportListRelease { candidate_key: found.picked, position },
        range: found.range,
        left: found.left,
    }))
}

#[cfg(test)]
#[path = "release_beside_tests.rs"]
mod tests;
