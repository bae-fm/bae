//! The queue's window after the playing track, in lane order or shuffle order.

use super::queue::{BridgeQueueEntry, ShownQueueEntry};
use bae_store::list_windows::{
    sql_bound, window_with_start, ListWindow, OrderKey, SortValue, WindowRead, WindowWithStart,
};
use bae_store::{statement_row, DbError, Store};

// Each window returns its ordering column first so coven can bound reruns at
// the final row. The windows from the top have no lower key.
coven::read!(
    WindowTopOrdered(limit: i64) { position: i64 },
    r#"
    SELECT item.position, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingOrdered AS lane)) AS item
    ORDER BY item.position
    LIMIT :limit
"#
);

coven::read!(
    WindowFromOrdered(from: i64, limit: i64) { position: i64 },
    r#"
    SELECT item.position, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingOrdered AS lane)) AS item
    WHERE item.position >= :from
    ORDER BY item.position
    LIMIT :limit
"#
);

coven::read!(
    WindowTopShuffled(limit: i64) { position: i64 },
    r#"
    SELECT item.position, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane)) AS item
    ORDER BY item.position
    LIMIT :limit
"#
);

coven::read!(
    WindowFromShuffled(from: i64, limit: i64) { position: i64 },
    r#"
    SELECT item.position, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane)) AS item
    WHERE item.position >= :from
    ORDER BY item.position
    LIMIT :limit
"#
);

// The places available to count or jump to in each order.
coven::fragment!(
    OrderedPlaces { entry: sql, place: sql },
    r#"
    SELECT lane.entry, lane.place
    FROM @bae_playback::tables::queue_upcoming::UpcomingOrdered AS lane
"#
);

coven::fragment!(
    ShuffledPlaces { entry: sql, place: sql },
    r#"
    SELECT lane.entry, lane.place
    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane
"#
);

coven::read!(
    CountOrdered { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::upcoming::OrderedPlaces AS upcoming
"#
);

coven::read!(
    CountBeforeOrdered(place: i64) { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::upcoming::OrderedPlaces AS upcoming
    WHERE upcoming.place < :place
"#
);

// The entry and place of the last of the first `:count` upcoming rows, both
// NULL when there are none. `MAX` is the one aggregate, so SQLite reads `entry`
// from the row with the greatest place.
coven::read!(
    LastOfFirstOrdered(count: i64) { entry: Option<i64>, place: Option<i64> },
    r#"
    SELECT first.entry AS entry, MAX(first.place) AS place
    FROM (SELECT upcoming.entry, upcoming.place
          FROM @crate::reads::upcoming::OrderedPlaces AS upcoming
          ORDER BY upcoming.place
          LIMIT :count) AS first
"#
);

coven::read!(
    CountShuffled { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::upcoming::ShuffledPlaces AS upcoming
"#
);

coven::read!(
    CountBeforeShuffled(place: i64) { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::upcoming::ShuffledPlaces AS upcoming
    WHERE upcoming.place < :place
"#
);

// The entry and place of the last of the first `:count` upcoming rows, both
// NULL when there are none. `MAX` is the one aggregate, so SQLite reads `entry`
// from the row with the greatest place.
coven::read!(
    LastOfFirstShuffled(count: i64) { entry: Option<i64>, place: Option<i64> },
    r#"
    SELECT first.entry AS entry, MAX(first.place) AS place
    FROM (SELECT upcoming.entry, upcoming.place
          FROM @crate::reads::upcoming::ShuffledPlaces AS upcoming
          ORDER BY upcoming.place
          LIMIT :count) AS first
"#
);

/// The key of the upcoming row of `entry` at `place`. The list sorts by the
/// place, and the entry names the row: a play numbers its places from 1 again,
/// so another entry can take a place.
fn key_of(entry: i64, place: i64) -> OrderKey {
    OrderKey::new(vec![SortValue::Integer(place), SortValue::Integer(entry)])
}

/// The place that `key` of the upcoming list names.
fn place_of(key: &OrderKey) -> Result<i64, DbError> {
    match key.values() {
        [SortValue::Integer(place), SortValue::Integer(_)] => Ok(*place),
        other => Err(DbError::unreadable("a key of the upcoming list", format!("{other:?}"))),
    }
}

/// The order key and the shown entry a window reads together.
type UpcomingRow = (i64, ShownQueueEntry);

/// The read of the upcoming list's `window`: its rows, and how many upcoming
/// tracks come before its key.
fn upcoming_window_read(
    shuffled: bool,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<UpcomingRow>>, DbError> {
    let rows = upcoming_rows_read(shuffled, window)?;
    window_with_start(window, rows, |key| {
        let place = place_of(key)?;
        Ok(match shuffled {
            true => coven::ReadAs::new(CountBeforeShuffledParams { place }, |row| row.count),
            false => coven::ReadAs::new(CountBeforeOrderedParams { place }, |row| row.count),
        })
    })
}

/// The read of the upcoming list's rows in `window`.
fn upcoming_rows_read(
    shuffled: bool,
    window: &ListWindow,
) -> Result<coven::ReadAs<UpcomingRow>, DbError> {
    let limit = sql_bound(window.limit);
    let from = window.from.as_ref().map(place_of).transpose()?;
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| (row.position, row.item))
        };
    }
    Ok(match (shuffled, from) {
        (false, None) => rows!(WindowTopOrderedParams { limit }),
        (false, Some(from)) => rows!(WindowFromOrderedParams { from, limit }),
        (true, None) => rows!(WindowTopShuffledParams { limit }),
        (true, Some(from)) => rows!(WindowFromShuffledParams { from, limit }),
    })
}

/// Follow one window of the tracks after the playing one.
pub(crate) fn subscribe_upcoming_window(
    store: &Store,
    shuffled: bool,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeQueueEntry>, DbError> {
    store
        .subscribe_reconfigurable(initial, move |window| upcoming_window_read(shuffled, window))
        .process(|window, read| {
            WindowRead::of(window, read, |(place, item)| {
                let key = key_of(item.entry, place);
                Ok((item.record()?, key))
            })
        })
}

/// Follow how many tracks come after the playing one. The count runs as its
/// own query, apart from the window's rows.
pub(crate) fn subscribe_upcoming_count(
    store: &Store,
    shuffled: bool,
) -> coven::LiveQuery<u64, bae_store::DbError> {
    match shuffled {
        true => store.subscribe_row(CountShuffledParams {}).process(|row| Ok(row.count)),
        false => store.subscribe_row(CountOrderedParams {}).process(|row| Ok(row.count)),
    }
}

/// The key of the upcoming track at `position`, or of the last one when the
/// lane ends before it, read on `sql`; `None` when nothing is upcoming.
fn upcoming_key_at_on(
    sql: &impl bae_store::ReadStatements,
    shuffled: bool,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let count = sql_bound(position.saturating_add(1));
    let (entry, place) = if shuffled {
        let row = statement_row(sql, &LastOfFirstShuffledParams { count })?;
        (row.entry, row.place)
    } else {
        let row = statement_row(sql, &LastOfFirstOrderedParams { count })?;
        (row.entry, row.place)
    };
    Ok(entry.zip(place).map(|(entry, place)| key_of(entry, place)))
}

/// The key of the upcoming track at `position`, or of the last one when the
/// lane ends before it; `None` when nothing is upcoming.
pub async fn upcoming_key_at(
    store: &Store,
    shuffled: bool,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    store.read(move |sql| upcoming_key_at_on(&sql, shuffled, position)).await
}

#[cfg(test)]
#[path = "upcoming_tests.rs"]
mod tests;
