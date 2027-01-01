//! What an arrow key, alone or with Shift, does in the Storage Manager list.
//! Only the desktop apps have the list, so phone builds leave these reads out.

use super::arrow_keys_by_storage::StorageBesideByStorageParams;
use super::order::{BesideOrder, StorageList};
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
        sort: crate::reads::storage_list::order::ListingOrder,
        stored: Option<i64>,
        search: Option<String>,
        release_ids: String,
        anchor: Option<String>,
        top: i64,
        upward: bool,
    ) { release_id: String, position: u64, is_picked: bool, left_behind: bool },
    r#"
    WITH asked AS MATERIALIZED (
        SELECT entry.{sort} AS lead, entry.album_title_sort_key, entry.created_at,
               entry.release_id,
               COUNT(*) OVER () AS count,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.album_title_sort_key,
                            entry.created_at, entry.release_id)
                   = iif(:upward, 1, COUNT(*) OVER ()) AS is_edge
        FROM @crate::reads::storage_list::reads::ListedReleases(
                 stored: :stored, search: :search) AS entry
        WHERE entry.release_id IN (SELECT id.value FROM json_each(:release_ids) AS id)),
    picked(release_id) AS MATERIALIZED (
        SELECT coalesce(
               iif(:upward,
                   (SELECT entry.release_id
                    FROM @crate::reads::storage_list::reads::ListedReleases(
                         stored: :stored, search: :search) AS entry
                    WHERE (entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id)
                          < (SELECT edge.lead, edge.album_title_sort_key,
                                    edge.created_at, edge.release_id
                             FROM asked AS edge
                             WHERE edge.is_edge)
                    ORDER BY entry.{sort} DESC, entry.album_title_sort_key DESC,
                             entry.created_at DESC, entry.release_id DESC
                    LIMIT 1),
                   (SELECT entry.release_id
                    FROM @crate::reads::storage_list::reads::ListedReleases(
                         stored: :stored, search: :search) AS entry
                    WHERE (entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id)
                          > (SELECT edge.lead, edge.album_title_sort_key,
                                    edge.created_at, edge.release_id
                             FROM asked AS edge
                             WHERE edge.is_edge)
                    ORDER BY entry.{sort}, entry.album_title_sort_key,
                             entry.created_at, entry.release_id
                    LIMIT 1)),
               (SELECT edge.release_id FROM asked AS edge WHERE edge.is_edge),
               (SELECT entry.release_id
                FROM @crate::reads::storage_list::reads::ListedReleases(
                     stored: :stored, search: :search) AS entry
                ORDER BY entry.{sort}, entry.album_title_sort_key,
                         entry.created_at, entry.release_id
                LIMIT 1 OFFSET :top))),
    ends AS MATERIALIZED (
        SELECT entry.{sort} AS lead, entry.album_title_sort_key, entry.created_at,
               entry.release_id,
               picked.release_id AS picked_id,
               MAX(entry.release_id = :anchor) OVER () AS shows_anchor,
               COUNT(*) OVER () AS count,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.album_title_sort_key,
                            entry.created_at, entry.release_id) AS number
        FROM picked
        CROSS JOIN @crate::reads::storage_list::reads::ListedReleases(
                 stored: :stored, search: :search) AS entry
        WHERE entry.release_id IN (picked.release_id, iif(picked.release_id IS NULL, NULL, :anchor))),
    ranged AS MATERIALIZED (
        SELECT entry.release_id, low.picked_id, low.shows_anchor,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.album_title_sort_key,
                            entry.created_at, entry.release_id) AS number
        FROM ends AS low
        CROSS JOIN ends AS high
        CROSS JOIN @crate::reads::storage_list::reads::ListedReleases(
                 stored: :stored, search: :search) AS entry
        WHERE low.number = 1 AND high.number = high.count
          AND entry.{sort} >= low.lead AND entry.{sort} <= high.lead
          AND (entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id)
              >= (low.lead, low.album_title_sort_key,
                   low.created_at, low.release_id)
          AND (entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id)
              <= (high.lead, high.album_title_sort_key,
                   high.created_at, high.release_id)),
    placed AS MATERIALIZED (
        SELECT at.release_id, counted.left_behind,
               (SELECT COUNT(*) FROM @crate::reads::storage_list::reads::ListedReleases(
                                 stored: :stored, search: :search) AS entry
                        WHERE entry.{sort} < at.{sort})
                     + (SELECT COUNT(*) FROM @crate::reads::storage_list::reads::ListedReleases(
                                 stored: :stored, search: :search) AS entry
                        WHERE entry.{sort} = at.{sort}
                          AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                              < (at.album_title_sort_key, at.created_at, at.release_id)) AS position
        FROM (SELECT ranged.release_id, 0 AS left_behind FROM ranged WHERE ranged.number = 1
              UNION ALL
              SELECT asked.release_id, 1 AS left_behind
              FROM asked
              WHERE asked.count = 1
                AND 1 = (SELECT ranged.shows_anchor FROM ranged LIMIT 1)
                AND asked.release_id NOT IN (SELECT ranged.release_id FROM ranged)) AS counted
        CROSS JOIN @crate::reads::storage_list::reads::SortedRelease AS at
                ON at.release_id = counted.release_id)
    SELECT ranged.release_id, first.position + ranged.number - 1 AS position,
           ranged.release_id = ranged.picked_id AS is_picked, 0 AS left_behind
    FROM ranged
    CROSS JOIN placed AS first ON first.left_behind = 0
    UNION ALL
    SELECT placed.release_id, placed.position, 0 AS is_picked, placed.left_behind
    FROM placed
    WHERE placed.left_behind = 1
    ORDER BY position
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
    macro_rules! beside {
        ($params:ident, $sort:expr) => {{
            let statement =
                $params { sort: $sort, stored, search, release_ids, anchor, top, upward };
            sort_beside(statement_rows(sql, &statement)?.into_iter().map(|row| BesideRow {
                id: row.release_id,
                position: row.position,
                is_picked: row.is_picked,
                left_behind: row.left_behind,
            }))
        }};
    }
    let found = match list.lead.beside() {
        BesideOrder::Listing(order) => beside!(StorageBesideParams, order),
        BesideOrder::Storage(order) => beside!(StorageBesideByStorageParams, order),
    };
    Ok(found.map(|found| BridgeStorageListExtension {
        release: BridgeStorageListRelease { release_id: found.picked, position: found.position },
        range: found.range,
        left: found.left,
    }))
}
