//! The queue's window after the playing track, in lane order or shuffle order.

use super::queue::ShownQueueEntry;
use crate::types::BridgeUpcomingEntry;
use bae_store::list_windows::{
    sql_bound, window_with_start, ListWindow, OrderKey, SortValue, WindowRead, WindowWithStart,
};
use bae_store::{statement_optional, DbError, Store};

// Each window returns its ordering column first so coven can bound reruns at
// the final row. The windows from the top have no lower key. Each row says
// which play filled the lane, so a row and its play arrive in one answer.
coven::read!(
    WindowTopOrdered(limit: i64) { position: i64, play: i64 },
    r#"
    SELECT item.position, play.first_entry AS play, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingOrdered AS lane)) AS item
    JOIN @bae_playback::tables::queue_reads::QueuePlay AS play ON 1
    ORDER BY item.position
    LIMIT :limit
"#
);

coven::read!(
    WindowFromOrdered(from: i64, limit: i64) { position: i64, play: i64 },
    r#"
    SELECT item.position, play.first_entry AS play, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingOrdered AS lane)) AS item
    JOIN @bae_playback::tables::queue_reads::QueuePlay AS play ON 1
    WHERE item.position >= :from
    ORDER BY item.position
    LIMIT :limit
"#
);

coven::read!(
    WindowTopShuffled(limit: i64) { position: i64, play: i64 },
    r#"
    SELECT item.position, play.first_entry AS play, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane)) AS item
    JOIN @bae_playback::tables::queue_reads::QueuePlay AS play ON 1
    ORDER BY item.position
    LIMIT :limit
"#
);

coven::read!(
    WindowFromShuffled(from: i64, limit: i64) { position: i64, play: i64 },
    r#"
    SELECT item.position, play.first_entry AS play, item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane)) AS item
    JOIN @bae_playback::tables::queue_reads::QueuePlay AS play ON 1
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

// The entry and place of the last of the first `:count` upcoming rows; no row
// when there are none.
coven::read!(
    LastOfFirstOrdered(count: i64) { entry: i64, place: i64 },
    r#"
    SELECT first.entry AS entry, first.place AS place
    FROM (SELECT upcoming.entry, upcoming.place
          FROM @crate::reads::upcoming::OrderedPlaces AS upcoming
          ORDER BY upcoming.place
          LIMIT :count) AS first
    ORDER BY first.place DESC
    LIMIT 1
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

// The entry and place of the last of the first `:count` upcoming rows; no row
// when there are none.
coven::read!(
    LastOfFirstShuffled(count: i64) { entry: i64, place: i64 },
    r#"
    SELECT first.entry AS entry, first.place AS place
    FROM (SELECT upcoming.entry, upcoming.place
          FROM @crate::reads::upcoming::ShuffledPlaces AS upcoming
          ORDER BY upcoming.place
          LIMIT :count) AS first
    ORDER BY first.place DESC
    LIMIT 1
"#
);

/// The key of the upcoming row of `entry` at `place`. The list sorts by the
/// place, and the entry names the row: a move renumbers the places between a
/// row's old and new one, and a play numbers its places from 1 again, so a
/// place can pass to another entry. The queue never gives an entry number to a
/// second row.
fn key_of(entry: i64, place: i64) -> OrderKey {
    OrderKey::with_id(entry, vec![SortValue::Integer(place)])
}

/// The place that `key` of the upcoming list has its row at.
fn place_of(key: &OrderKey) -> Result<i64, DbError> {
    match key.values() {
        [SortValue::Integer(place)] => Ok(*place),
        other => Err(DbError::unreadable("a key of the upcoming list", format!("{other:?}"))),
    }
}

/// The order key, the play and the shown entry a window reads together.
type UpcomingRow = (i64, i64, ShownQueueEntry);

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
            coven::ReadAs::new($statement, |row| (row.position, row.play, row.item))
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
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeUpcomingEntry>, DbError> {
    store
        .subscribe_reconfigurable(initial, move |window| upcoming_window_read(shuffled, window))
        .process(|window, read| {
            WindowRead::of(window, read, |(place, play, item)| {
                let key = key_of(item.entry, place);
                Ok((BridgeUpcomingEntry { play, entry: item.record()? }, key))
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
    Ok(if shuffled {
        statement_optional(sql, &LastOfFirstShuffledParams { count })?
            .map(|row| key_of(row.entry, row.place))
    } else {
        statement_optional(sql, &LastOfFirstOrderedParams { count })?
            .map(|row| key_of(row.entry, row.place))
    })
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

#[cfg(feature = "test-utils")]
#[path = "upcoming_cost.rs"]
pub(crate) mod cost;

#[cfg(test)]
#[path = "upcoming_tests.rs"]
mod tests;
