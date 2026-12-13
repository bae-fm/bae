//! The queue's window after the playing track, in lane order or shuffle order.

use super::queue::{BridgeQueueEntry, ShownQueueEntry};
use bae_store::list_windows::{sql_bound, ListWindow, OrderKey, SortValue, WindowRead};
use bae_store::{statement_row, DbError, Store};

// Each window returns its ordering column first so coven can bound reruns at
// the final row. The windows from the top have no lower key.
coven::read!(
    WindowTopOrdered(limit: i64) { position: i64 },
    r#"
    SELECT item.position, item.*
    FROM @crate::reads::playback::queue::ShownQueueEntry(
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
    FROM @crate::reads::playback::queue::ShownQueueEntry(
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
    FROM @crate::reads::playback::queue::ShownQueueEntry(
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
    FROM @crate::reads::playback::queue::ShownQueueEntry(
        lane_rows: (SELECT lane.entry, lane.track_id, lane.place AS position, 1 AS in_context
                    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane)) AS item
    WHERE item.position >= :from
    ORDER BY item.position
    LIMIT :limit
"#
);

// The places available to count or jump to in each order.
coven::fragment!(
    OrderedPlaces { place: sql },
    r#"
    SELECT lane.place
    FROM @bae_playback::tables::queue_upcoming::UpcomingOrdered AS lane
"#
);

coven::fragment!(
    ShuffledPlaces { place: sql },
    r#"
    SELECT lane.place
    FROM @bae_playback::tables::queue_upcoming::UpcomingShuffled AS lane
"#
);

coven::read!(
    CountOrdered { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::playback::upcoming::OrderedPlaces AS upcoming
"#
);

coven::read!(
    CountBeforeOrdered(place: i64) { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::playback::upcoming::OrderedPlaces AS upcoming
    WHERE upcoming.place < :place
"#
);

// The place of the last of the first `:count` upcoming rows, NULL when there
// are none.
coven::read!(
    LastPlaceOfFirstOrdered(count: i64) { place: Option<i64> },
    r#"
    SELECT MAX(first.place) AS place
    FROM (SELECT upcoming.place
          FROM @crate::reads::playback::upcoming::OrderedPlaces AS upcoming
          ORDER BY upcoming.place
          LIMIT :count) AS first
"#
);

coven::read!(
    CountShuffled { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::playback::upcoming::ShuffledPlaces AS upcoming
"#
);

coven::read!(
    CountBeforeShuffled(place: i64) { count: u64 },
    r#"
    SELECT COUNT(*) AS count
    FROM @crate::reads::playback::upcoming::ShuffledPlaces AS upcoming
    WHERE upcoming.place < :place
"#
);

// The place of the last of the first `:count` upcoming rows, NULL when there
// are none.
coven::read!(
    LastPlaceOfFirstShuffled(count: i64) { place: Option<i64> },
    r#"
    SELECT MAX(first.place) AS place
    FROM (SELECT upcoming.place
          FROM @crate::reads::playback::upcoming::ShuffledPlaces AS upcoming
          ORDER BY upcoming.place
          LIMIT :count) AS first
"#
);

/// The key of the upcoming row at `place`: the place is the whole of it.
fn key_of(place: i64) -> OrderKey {
    OrderKey::new(vec![SortValue::Integer(place)])
}

/// The place that `key` of the upcoming list names.
fn place_of(key: &OrderKey) -> Result<i64, DbError> {
    match key.values() {
        [SortValue::Integer(place)] => Ok(*place),
        other => Err(DbError::unreadable("a key of the upcoming list", format!("{other:?}"))),
    }
}

/// The order key and the shown entry a window reads together.
type UpcomingRow = (i64, ShownQueueEntry);

fn upcoming_window_read(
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
        .process(|window, rows| {
            let rows = rows
                .into_iter()
                .map(|(place, item)| Ok((item.record()?, key_of(place))))
                .collect::<Result<_, DbError>>()?;
            Ok(WindowRead { window: window.clone(), rows })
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

/// Follow how many upcoming tracks come before the row at `initial`, a count
/// over an index range; when the caller changes the key, the same live query
/// counts again for the new key.
pub(crate) fn subscribe_upcoming_position(
    store: &Store,
    shuffled: bool,
    initial: OrderKey,
) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
    store
        .subscribe_reconfigurable(initial, move |key| {
            let place = place_of(key)?;
            Ok(match shuffled {
                true => coven::ReadAs::new(CountBeforeShuffledParams { place }, |row| row.count),
                false => coven::ReadAs::new(CountBeforeOrderedParams { place }, |row| row.count),
            })
        })
        .process(|_, counts| bae_store::exactly_one::<coven::ReadAs<u64>, _>(counts))
}

/// The key of the upcoming track at `position`, or of the last one when the
/// lane ends before it, read on `sql`; `None` when nothing is upcoming.
fn upcoming_key_at_on(
    sql: &impl bae_store::ReadStatements,
    shuffled: bool,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let count = sql_bound(position.saturating_add(1));
    let place = if shuffled {
        statement_row(sql, &LastPlaceOfFirstShuffledParams { count })?.place
    } else {
        statement_row(sql, &LastPlaceOfFirstOrderedParams { count })?.place
    };
    Ok(place.map(key_of))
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
