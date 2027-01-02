//! The Downloads list's reads: its window, with how many downloads come before
//! it, how many it has, the key of the one at a position, and how many are in
//! each phase. The list's order is the order asked, and a download's key is its
//! place in it.

use crate::types::{BridgeDownloadOp, BridgeQueueWait};
use bae_bridge_shared::BridgeCountLabel;
use bae_store::list_windows::{
    sql_bound, window_with_start, ListWindow, OrderKey, RowsWithStart, SortValue, WindowRead,
    WindowWithStart,
};
use bae_store::{statement_optional, DbError, ReadContext, Store};
use bae_transfers::queue_counts::DownloadQueueHold;
use bae_transfers::ReleaseQueueProgress;

// The entries at or after the place `from`, at most `limit` of them: picked
// first by their places, so a download queued after a full window doesn't rerun
// it, and then shown. A window read returns its order's column ahead of any
// `*`, which coven needs to narrow a full window to the writes at or before its
// last row.
coven::read!(
    DownloadWindow(from: i64, limit: i64) { position: i64 },
    r#"
    SELECT picked.position, shown.*
    FROM (SELECT entry.position, entry.release_id
          FROM @bae_transfers::download_rows::DownloadQueuePlace AS entry
          WHERE entry.position >= :from
          ORDER BY entry.position
          LIMIT :limit) AS picked
    CROSS JOIN @crate::reads::transfer_rows::ShownDownload AS shown
            ON shown.release_id = picked.release_id
    ORDER BY picked.position
    LIMIT :limit
"#
);

// [`DownloadWindow`], from the list's top.
coven::read!(
    DownloadTop(limit: i64) { position: i64 },
    r#"
    SELECT picked.position, shown.*
    FROM (SELECT entry.position, entry.release_id
          FROM @bae_transfers::download_rows::DownloadQueuePlace AS entry
          ORDER BY entry.position
          LIMIT :limit) AS picked
    CROSS JOIN @crate::reads::transfer_rows::ShownDownload AS shown
            ON shown.release_id = picked.release_id
    ORDER BY picked.position
    LIMIT :limit
"#
);

// How many entries the list has.
coven::read!(
    DownloadListLength { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_transfers::download_rows::DownloadQueuePlace AS entry
"#
);

// How many entries come before the place `position`.
coven::read!(
    DownloadsBefore(position: i64) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_transfers::download_rows::DownloadQueuePlace AS entry
    WHERE entry.position < :position
"#
);

// The place of the entry at `index`, counted from the list's top, or of the
// last entry when the list ends before it. SQLite reads the offset -1 of an
// empty list as 0, where there is no row.
coven::read!(
    DownloadPlaceAt(index: i64) { position: i64 },
    r#"
    SELECT entry.position
    FROM @bae_transfers::download_rows::DownloadQueuePlace AS entry
    ORDER BY entry.position
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*)
         FROM @bae_transfers::download_rows::DownloadQueuePlace AS counted) - 1)
"#
);

// How many entries of the queue are in each phase, as the parts of the Pinning
// screen's summary line, what holds the queue back and whether the person
// paused it.
coven::read!(
    DownloadCountsShown {
        queued: u32,
        active: u32,
        waiting: u32,
        failed: u32,
        has_entries: bool,
        has_failures: bool,
        paused: bool,
    }
    record Option<BridgeDownloadCounts> {
        pin_summary: Vec<bae_bridge_shared::BridgeCountLabel> =
            crate::reads::download_queue::pin_summary(queued, active, waiting, failed),
        has_entries,
        has_failures,
        wait: Option<crate::types::BridgeQueueWait> = crate::reads::download_queue::wait(hold)?,
        paused,
    },
    r#"
    SELECT tally.queued, tally.active, tally.waiting, tally.failed, tally.has_entries,
           tally.has_failures, hold.download_paused AS paused, hold.*
    FROM @bae_transfers::queue_counts::DownloadQueueTally AS tally
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS hold ON 1
"#
);

/// The Pinning screen's summary line for the queue's counts: its parts in
/// core's order, which the UI resolves and joins. Only a phone has the Pinning
/// screen, and a phone's download queue holds only pins; a desktop's holds
/// moves-to-this-device too, which these words would call pinning, so no
/// desktop shows the line.
pub(crate) fn pin_summary(
    queued: u32,
    active: u32,
    waiting: u32,
    failed: u32,
) -> Vec<BridgeCountLabel> {
    ReleaseQueueProgress { queued, active, failed }.pin_summary_parts(waiting)
}

pub(crate) fn wait(hold: DownloadQueueHold) -> Result<Option<BridgeQueueWait>, DbError> {
    Ok(hold.wait()?.map(BridgeQueueWait::from_core))
}

/// The key of the entry at the place `position`.
fn key_of(position: i64) -> OrderKey {
    OrderKey::new(vec![SortValue::Integer(position)])
}

/// The place `key` names. Only [`key_of`] makes the list's keys.
fn place_of(key: &OrderKey) -> Result<i64, DbError> {
    match key.values() {
        [SortValue::Integer(position)] => Ok(*position),
        values => Err(DbError::unreadable("a download list key", values)),
    }
}

/// An entry of the list as its window's read returns it: its place and the
/// entry.
type ListedDownload = (i64, crate::reads::transfer_rows::ShownDownload);

/// The read of the list's `window`: its entries, and how many come before its
/// key.
fn download_window_read(
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<ListedDownload>>, DbError> {
    window_with_start(window, download_rows_read(window)?, downloads_before_read)
}

/// The read of the list's entries in `window`: from the list's top with a
/// statement of its own, else from the window's key.
fn download_rows_read(window: &ListWindow) -> Result<coven::ReadAs<ListedDownload>, DbError> {
    let limit = sql_bound(window.limit);
    Ok(match &window.from {
        None => coven::ReadAs::new(DownloadTopParams { limit }, |row| (row.position, row.shown)),
        Some(from) => {
            coven::ReadAs::new(DownloadWindowParams { from: place_of(from)?, limit }, |row| {
                (row.position, row.shown)
            })
        }
    })
}

/// `window` from what its read returned.
fn download_window_of(
    window: &ListWindow,
    read: RowsWithStart<ListedDownload>,
) -> Result<WindowRead<BridgeDownloadOp>, DbError> {
    WindowRead::of(window, read, |(position, shown)| Ok((shown.record()?, key_of(position))))
}

/// The read of how many entries of the list come before the entry at `key`.
fn downloads_before_read(key: &OrderKey) -> Result<coven::ReadAs<u64>, DbError> {
    let statement = DownloadsBeforeParams { position: place_of(key)? };
    Ok(coven::ReadAs::new(statement, |row| row.entries))
}

/// The key of the entry at `index`, or of the last one when the list ends
/// before it; `None` for an empty list.
fn download_key_at_on(sql: &ReadContext<'_>, index: u64) -> Result<Option<OrderKey>, DbError> {
    Ok(statement_optional(sql, &DownloadPlaceAtParams { index: sql_bound(index) })?
        .map(|row| key_of(row.position)))
}

/// Follow one window of the list: the entries from one on, in the order
/// queued.
pub(crate) fn subscribe_download_window(
    store: &Store,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeDownloadOp>, DbError> {
    store.subscribe_reconfigurable(initial, download_window_read).process(download_window_of)
}

/// Follow how many entries the list has, apart from its windows' rows.
pub(crate) fn subscribe_download_row_count(store: &Store) -> coven::LiveQuery<u64, DbError> {
    store.subscribe_row(DownloadListLengthParams {}).process(|row| Ok(row.entries))
}

/// The key of the entry at `position`, or of the last one when the list ends
/// before it; `None` for an empty list.
pub(crate) async fn download_key_at(
    store: &Store,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    store.read(move |sql| download_key_at_on(&sql, position)).await
}

/// Follow how many downloads are in each phase, as the Pinning screen's
/// summary, and whether the queue is paused.
pub(crate) fn subscribe_download_counts(
    store: &Store,
) -> coven::LiveQuery<BridgeDownloadCounts, DbError> {
    store.subscribe(DownloadCountsShownParams {}).process(|rows| {
        DownloadCountsShownRow::records(rows)?
            .ok_or_else(|| DbError::unreadable("the download queue's counts", "no row"))
    })
}

#[cfg(feature = "test-utils")]
#[path = "download_queue_cost.rs"]
pub(crate) mod cost;

#[cfg(test)]
#[path = "download_queue_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "download_queue_originals_tests.rs"]
mod originals_tests;
