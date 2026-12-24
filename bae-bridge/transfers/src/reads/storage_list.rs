//! The Storage Manager's list: its window, its count and total size, the
//! position of a key in it, the key at a position and the releases a
//! selection takes, each a live read or a read of its own under the list's
//! sort, filter and search.
//!
//! Each sort has its own compiled reads. A list no search narrows reads from
//! the sort's index (`storage.sql`), so its window sorts nothing.

use crate::types::{
    BridgeStorageFilter, BridgeStorageListExtension, BridgeStorageListRelease, BridgeStorageRow,
    BridgeStorageSort,
};
use bae_store::list_windows::{ListWindow, OrderKey, WindowRead};
use bae_store::{statement_rows, DbError, ReadContext, Store};
use order::{StorageList, StorageScope};

mod found_reads;
mod kept_window_reads;
mod key_reads;
mod lists;
pub(crate) mod order;
mod position_reads;
mod reads;
mod top_reads;
mod window_reads;

pub(crate) use lists::{storage_key_at_on, storage_rows_before_read, storage_window_read};
#[cfg(test)]
pub(crate) use lists::{storage_rows_before_on, storage_window_on};

/// How many releases the Storage Manager list holds, their files' total size,
/// and whether a search narrows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StorageCounts {
    pub(crate) rows: u64,
    pub(crate) total_size: u64,
    /// Whether the search text narrows the list: it is a library search, not
    /// blank.
    pub(crate) searching: bool,
}

// The stored totals: how many releases the library holds and their files'
// total size, from the stored totals' two rows.
coven::read!(
    AllStorageTotals { release_count: Option<u64>, total_size: Option<u64> },
    r#"
    SELECT SUM(held.release_count) AS release_count, SUM(held.total_size) AS total_size
    FROM @bae_views::fragments::StorageTotals AS held
"#
);

// How many releases hold the `stored` value `stored` and their files' total
// size, from its stored totals.
coven::read!(
    KeptStorageTotals(stored: i64) { release_count: u64, total_size: u64 },
    r#"
    SELECT held.release_count, held.total_size
    FROM @bae_views::fragments::StorageTotals AS held
    WHERE held.stored = :stored
"#
);

/// The count and total size a stored totals read returns; `None` where the
/// stored totals hold no row to sum.
type StoredTotals = Option<(u64, u64)>;

/// The read of how many releases the list of `scope` holds and their files'
/// total size: the stored totals (`storage_totals.sql`), and for a list a
/// search narrows, a count over the releases the search finds.
fn storage_counts_read(scope: &StorageScope) -> coven::ReadAs<StoredTotals> {
    match scope {
        StorageScope::All => coven::ReadAs::new(AllStorageTotalsParams {}, |row| {
            row.release_count.zip(row.total_size)
        }),
        StorageScope::Kept(stored) => {
            coven::ReadAs::new(KeptStorageTotalsParams { stored: *stored }, |row| {
                Some((row.release_count, row.total_size))
            })
        }
        StorageScope::Found { pattern, stored } => {
            let statement =
                found_reads::FoundTotalsParams { search: Some(pattern.clone()), stored: *stored };
            coven::ReadAs::new(statement, |found| Some((found.found, found.total_size)))
        }
    }
}

/// The count and total size from the one row a stored totals read returned.
fn storage_totals_of(rows: Vec<StoredTotals>) -> Result<(u64, u64), DbError> {
    bae_store::exactly_one::<coven::ReadAs<StoredTotals>, _>(rows)?
        .ok_or_else(|| DbError::unreadable("the stored totals", None::<String>))
}

/// How many releases the list of `scope` holds and their files' total size.
#[cfg(test)]
pub(crate) fn storage_counts_on(
    sql: &ReadContext<'_>,
    scope: &StorageScope,
) -> Result<(u64, u64), DbError> {
    storage_totals_of(sql.reads(&storage_counts_read(scope))?)
}

/// Follow one window of the Storage Manager list under `sort`, `filter` and
/// the search text `search`: the rows from a key of its order on.
pub(crate) fn subscribe_storage_window(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeStorageRow>, DbError> {
    let list = StorageList::new(sort, filter, search);
    store
        .subscribe_reconfigurable(initial, move |window| storage_window_read(&list, window))
        .process(lists::storage_window_of)
}

/// Follow how many releases the Storage Manager list holds under `filter`
/// and `search`, and their files' total size. This count is a query of
/// its own, apart from the windows' rows, because every release added or
/// removed changes it.
pub(crate) fn subscribe_storage_count(
    store: &Store,
    filter: BridgeStorageFilter,
    search: &str,
) -> coven::LiveQuery<StorageCounts, DbError> {
    let scope = StorageScope::new(filter, search);
    let searching = matches!(scope, StorageScope::Found { .. });
    store.subscribe(storage_counts_read(&scope)).process(move |rows| {
        let (rows, total_size) = storage_totals_of(rows)?;
        Ok(StorageCounts { rows, total_size, searching })
    })
}

/// Follow how many releases of the Storage Manager list come before the row
/// at a key. The caller sets a new key on the same live query.
pub(crate) fn subscribe_storage_position(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    initial: OrderKey,
) -> coven::ReconfigurableLiveQuery<OrderKey, u64, DbError> {
    let list = StorageList::new(sort, filter, search);
    store
        .subscribe_reconfigurable(initial, move |key| storage_rows_before_read(&list, key))
        .process(|_, before| bae_store::exactly_one::<coven::ReadAs<u64>, _>(before))
}

/// The releases the Storage Manager list under `sort`, `filter` and the
/// `search` text shows from the release `from` to the release `to`, both
/// included, in the list's order: what a Shift-click selects. The one the
/// list holds when it holds only one of the two, and none when it holds
/// neither.
pub(crate) async fn storage_ids_between(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    from: &str,
    to: &str,
) -> Result<Vec<String>, DbError> {
    let list = StorageList::new(sort, filter, search);
    let (from, to) = (from.to_string(), to.to_string());
    store.read(move |sql| storage_ids_between_on(&sql, &list, from, to)).await
}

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

/// Where the Storage Manager list under `sort`, `filter` and the `search`
/// text shows the release `release_id`; `None` when it does not show it.
pub(crate) async fn storage_release_position(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    release_id: &str,
) -> Result<Option<u64>, DbError> {
    let list = StorageList::new(sort, filter, search);
    let release_id = release_id.to_string();
    store.read(move |sql| storage_release_position_on(&sql, &list, release_id)).await
}

/// Every release the Storage Manager list under `filter` and the `search`
/// text shows: what Select All selects.
pub(crate) async fn storage_ids(
    store: &Store,
    filter: BridgeStorageFilter,
    search: &str,
) -> Result<Vec<String>, DbError> {
    let scope = StorageScope::new(filter, search);
    store.read(move |sql| storage_ids_on(&sql, &scope)).await
}

/// The key of the release at `position` of the Storage Manager list, or of
/// its last row when it ends before it; `None` for an empty list.
pub(crate) async fn storage_key_at(
    store: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let list = StorageList::new(sort, filter, search);
    store.read(move |sql| storage_key_at_on(&sql, &list, position)).await
}

/// The releases `list` shows from the release `from` to the release `to`,
/// both included, in its order.
fn storage_ids_between_on(
    sql: &ReadContext<'_>,
    list: &StorageList,
    from: String,
    to: String,
) -> Result<Vec<String>, DbError> {
    let (stored, search) = list.scope.bound();
    let statement = reads::StorageBetweenParams { sort: list.lead, stored, search, from, to };
    Ok(statement_rows(sql, &statement)?.into_iter().map(|row| row.release_id).collect())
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
    let statement = reads::StorageBesideParams {
        sort: list.lead,
        stored,
        search,
        release_ids,
        anchor,
        top,
        upward,
    };
    let mut picked = None;
    let mut range = Vec::new();
    let mut left = None;
    for row in statement_rows(sql, &statement)? {
        if row.left_behind {
            left = Some(row.release_id);
            continue;
        }
        if row.is_picked {
            let release_id = row.release_id.clone();
            picked = Some(BridgeStorageListRelease { release_id, position: row.position });
        }
        range.push(row.release_id);
    }
    Ok(picked.map(|release| BridgeStorageListExtension { release, range, left }))
}

/// Where `list` shows the release `release_id`.
fn storage_release_position_on(
    sql: &ReadContext<'_>,
    list: &StorageList,
    release_id: String,
) -> Result<Option<u64>, DbError> {
    let (stored, search) = list.scope.bound();
    let statement =
        reads::StorageReleasePositionParams { sort: list.lead, stored, search, release_id };
    Ok(statement_rows(sql, &statement)?.into_iter().next().map(|row| row.position))
}

/// Every release the list of `scope` shows.
fn storage_ids_on(sql: &ReadContext<'_>, scope: &StorageScope) -> Result<Vec<String>, DbError> {
    let (stored, search) = scope.bound();
    Ok(statement_rows(sql, &reads::StorageIdsParams { stored, search })?
        .into_iter()
        .map(|row| row.release_id)
        .collect())
}

#[cfg(test)]
#[path = "storage_list_cost_tests.rs"]
mod cost_tests;
#[cfg(test)]
#[path = "storage_release_beside_tests.rs"]
mod release_beside_tests;
#[cfg(test)]
#[path = "storage_list_sort_tests.rs"]
mod sort_tests;
#[cfg(test)]
#[path = "storage_list_tests.rs"]
mod tests;
