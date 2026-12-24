//! What an arrow key, alone or with Shift, does in the Storage Manager list.
//! Only the desktop apps have the list, so phone builds leave these reads out.

use super::order::StorageList;
use crate::types::{
    BridgeStorageFilter, BridgeStorageListExtension, BridgeStorageListRelease, BridgeStorageSort,
};
use bae_bridge_shared::lists::beside::{sort_beside, BesideRow};
use bae_store::{statement_rows, DbError, ReadContext, Store};

// The release an arrow key picks in the list under a sort, a filter and a
// search, and where the list shows it. The key starts at the last of
// `release_ids` (a JSON array) in the list's order going down, and at the
// first of them going `upward`, and picks the next release past that one, or
// that one when the list shows none past it. When the list shows none of
// `release_ids`, the key picks the first release at or past the position
// `top`.
//
// The rows are the releases from the release `anchor` to the one picked, in
// the list's order, or the one picked alone when the list does not show
// `anchor`. When the list shows `anchor` and the one release of `release_ids`,
// and that release is outside those rows, its row comes too, marked
// `left_behind`. No rows when there is no release to pick.
coven::read!(
    StorageBeside(
        sort: crate::reads::storage_list::order::StorageLead,
        stored: Option<i64>,
        search: Option<String>,
        release_ids: String,
        anchor: Option<String>,
        top: i64,
        upward: bool,
    ) { release_id: String, position: u64, is_picked: bool, left_behind: bool },
    r#"
    WITH ranked AS MATERIALIZED (
             SELECT entry.release_id,
                    ROW_NUMBER() OVER (
                        ORDER BY entry.{sort}, entry.album_title_sort_key,
                                 entry.created_at, entry.release_id) AS number
             FROM @bae_views::fragments::ReleaseListing AS entry
             WHERE (:stored IS NULL OR entry.stored = :stored)
               AND (:search IS NULL OR entry.album_id IN (
                        SELECT found.album_id
                        FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found))),
         ends AS (
             SELECT MIN(ranked.number) AS low, MAX(ranked.number) AS high
             FROM ranked
             WHERE ranked.release_id IN (SELECT asked.value FROM json_each(:release_ids) AS asked)),
         picked(number) AS (
             SELECT ranked.number
             FROM ranked
             CROSS JOIN ends
             WHERE CASE WHEN ends.low IS NULL THEN ranked.number > :top
                        WHEN :upward THEN ranked.number <= ends.low
                        ELSE ranked.number >= ends.high END
             ORDER BY ends.low IS NOT NULL AND ranked.number = iif(:upward, ends.low, ends.high),
                      iif(ends.low IS NOT NULL AND :upward, -ranked.number, ranked.number)
             LIMIT 1),
         anchored(number) AS (
             SELECT ranked.number FROM ranked WHERE ranked.release_id = :anchor),
         span(low, high) AS (
             SELECT min(picked.number, coalesce(anchored.number, picked.number)),
                    max(picked.number, coalesce(anchored.number, picked.number))
             FROM picked
             LEFT JOIN anchored),
         behind(number) AS (
             SELECT ends.low
             FROM ends
             CROSS JOIN span
             CROSS JOIN anchored
             WHERE ends.low = ends.high AND ends.low NOT BETWEEN span.low AND span.high)
    SELECT ranked.release_id, ranked.number - 1 AS position,
           ranked.number = picked.number AS is_picked,
           ranked.number IS behind.number AS left_behind
    FROM ranked
    CROSS JOIN picked
    CROSS JOIN span
    LEFT JOIN behind
    WHERE ranked.number BETWEEN span.low AND span.high OR ranked.number = behind.number
    ORDER BY ranked.number
"#
);

/// The release an arrow key picks in the Storage Manager list under `sort`,
/// `filter` and the `search` text, moving down the list, or up it when
/// `upward`: the next release past the last of `release_ids` going down, or
/// past the first of them going up, and that release itself when the list
/// shows none past it. When the list shows none of `release_ids`, the first
/// release at or past the position `top`; `None` when there is none.
pub(crate) async fn storage_release_beside(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    release_ids: &[String],
    top: u64,
    upward: bool,
) -> Result<Option<BridgeStorageListRelease>, DbError> {
    let found =
        storage_extend_beside(store, sort, filter, search, release_ids, None, top, upward).await?;
    Ok(found.map(|found| found.release))
}

/// The release [`storage_release_beside`] picks, with the releases from
/// `anchor` to it, or it alone when the list does not show `anchor`, and the
/// release the key leaves behind: the one of `release_ids`, when `release_ids`
/// holds one, the list shows it and `anchor`, and it is outside that range.
#[expect(
    clippy::too_many_arguments,
    reason = "the list's sort, filter and search, and what the key moves from"
)]
pub(crate) async fn storage_extend_beside(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    release_ids: &[String],
    anchor: Option<&str>,
    top: u64,
    upward: bool,
) -> Result<Option<BridgeStorageListExtension>, DbError> {
    let list = StorageList::new(sort, filter, search);
    let release_ids = serde_json::to_string(release_ids)
        .map_err(|error| DbError::encode("release ids to move from", error))?;
    let anchor = anchor.map(str::to_string);
    // A position past what SQLite counts to is past the list's end.
    let top = i64::try_from(top).unwrap_or(i64::MAX);
    store
        .read(move |sql| storage_extend_beside_on(&sql, &list, release_ids, anchor, top, upward))
        .await
}

/// What an arrow key does in `list` from the releases of the JSON array
/// `release_ids`, with the range from `anchor`.
fn storage_extend_beside_on(
    sql: &ReadContext<'_>,
    list: &StorageList,
    release_ids: String,
    anchor: Option<String>,
    top: i64,
    upward: bool,
) -> Result<Option<BridgeStorageListExtension>, DbError> {
    let (stored, search) = list.scope.bound();
    let statement =
        StorageBesideParams { sort: list.lead, stored, search, release_ids, anchor, top, upward };
    let rows = statement_rows(sql, &statement)?.into_iter().map(|row| BesideRow {
        id: row.release_id,
        position: row.position,
        is_picked: row.is_picked,
        left_behind: row.left_behind,
    });
    Ok(sort_beside(rows).map(|found| BridgeStorageListExtension {
        release: BridgeStorageListRelease { release_id: found.picked, position: found.position },
        range: found.range,
        left: found.left,
    }))
}
