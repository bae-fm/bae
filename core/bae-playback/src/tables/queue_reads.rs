//! Facts about the playback queue, reads used by playback commands, and test reads.

use super::*;
use crate::{ContextSource, RepeatMode};
#[cfg(any(test, feature = "test-utils"))]
use crate::{QueueEntry, QueueEntryId};

// How the queue repeats.
coven::fragment!(
    QueueRepeat { repeat: crate::RepeatMode },
    r#"
    SELECT queue.repeat
    FROM playback_queue AS queue
"#
);

impl QueueRepeat {
    /// How the queue repeats.
    pub fn into_mode(self) -> RepeatMode {
        self.repeat
    }
}

coven::read!(
    RepeatNow,
    r#"
    SELECT queue.*
    FROM @crate::tables::queue_reads::QueueRepeat AS queue
"#
);

// Whether shuffle is on, including before the queue has a context.
coven::fragment!(
    QueueShuffle complete { shuffled: bool },
    r#"
    SELECT queue.shuffled
    FROM playback_queue AS queue
"#
);

// What the context lane plays from, while it has a cursor.
coven::fragment!(
    QueueSource complete { source_kind: String },
    r#"
    SELECT queue.source_kind, queue.source_release_id
    FROM playback_queue AS queue
    WHERE queue.source_kind IS NOT NULL
"#
);

impl QueueSource {
    /// The source that the queue records for its context lane.
    pub fn into_source(self) -> Result<ContextSource, DbError> {
        let release_id = self.source_release_id;
        ContextSource::from_columns(&self.source_kind, release_id.clone()).map_err(|_unwritten| {
            DbError::unreadable(
                "playback_queue.source_kind and source_release_id",
                (&self.source_kind, &release_id),
            )
        })
    }
}

// The play that filled the context lane, named by the entry number of its
// first row, while the lane has one.
coven::fragment!(
    QueuePlay complete { first_entry: i64 },
    r#"
    SELECT queue.first_entry
    FROM playback_queue AS queue
    WHERE queue.first_entry IS NOT NULL
"#
);

// The entries of the manual lane, in the order their positions specify.
coven::fragment!(
    ManualQueueEntries complete { entry: i64, track_id: String, position: i64 },
    r#"
    SELECT manual.entry, manual.track_id, manual.position
    FROM playback_manual AS manual
"#
);

// Whether the transport can step either way, and whether nothing is to play
// after the playing track. The playing track is the one at the lane's cursor, in
// shuffled order when shuffle is on and in list order otherwise; with no cursor,
// no track comes before or after it. Each order has a check of its own, which
// finds a track by that order's index and reads the cursor only while the queue
// is in that order.
// `follows` is true when a track plays after the playing track: a track in Up
// Next, or a track in the context lane past its cursor. `has_next` is true
// when `follows` is true or repeat is on, and `is_empty` is true when
// `follows` is false.
coven::fragment!(
    QueueFlags complete { has_next: bool, has_previous: bool, is_empty: bool },
    r#"
    WITH flagged AS (
        SELECT queue.repeat,
               EXISTS (SELECT 1 FROM playback_manual)
               OR EXISTS (SELECT 1 FROM playback_context AS later
                          WHERE later.ordered > iif(queue.shuffled, NULL, queue.ordered_cursor))
               OR EXISTS (SELECT 1 FROM playback_context AS later
                          WHERE later.shuffled > iif(queue.shuffled, queue.shuffled_cursor, NULL))
                   AS follows,
               EXISTS (SELECT 1 FROM playback_context AS earlier
                       WHERE earlier.ordered < iif(queue.shuffled, NULL, queue.ordered_cursor))
               OR EXISTS (SELECT 1 FROM playback_context AS earlier
                          WHERE earlier.shuffled < iif(queue.shuffled, queue.shuffled_cursor, NULL))
                   AS before
        FROM playback_queue AS queue)
    SELECT flagged.repeat <> 'off' OR flagged.follows AS has_next,
           flagged.before AS has_previous,
           NOT flagged.follows AS is_empty
    FROM flagged
"#
);

// The next entries in playback order, up to the requested count: the manual lane
// then the context lane after the playing track in the queue's current order.
// Each part reads up to that count through the index of its order,
// from where the part starts. The fragment has one
// context part for each order, and each reads its cursor from the queue row
// only while the queue reads in that order, so the other part reads no rows.
coven::fragment!(
    NextQueueEntries complete with requested(max_entries INTEGER) {
        entry: sql, track_id: String, position: sql, in_context: sql,
    },
    r#"
    SELECT merged.entry, merged.track_id, merged.position, merged.in_context
    FROM (
        SELECT * FROM (
            SELECT manual.entry, manual.track_id, 0 AS in_context, manual.position
            FROM playback_manual AS manual
            ORDER BY manual.position LIMIT (SELECT max_entries FROM requested))
        UNION ALL SELECT * FROM (
            SELECT lane.entry, lane.track_id, 1, lane.ordered
            FROM playback_context AS lane
            WHERE lane.ordered > (SELECT queue.ordered_cursor FROM playback_queue AS queue
                                  WHERE queue.shuffled = 0)
            ORDER BY lane.ordered LIMIT (SELECT max_entries FROM requested))
        UNION ALL SELECT * FROM (
            SELECT lane.entry, lane.track_id, 1, lane.shuffled
            FROM playback_context AS lane
            WHERE lane.shuffled > (SELECT queue.shuffled_cursor FROM playback_queue AS queue
                                   WHERE queue.shuffled = 1)
            ORDER BY lane.shuffled LIMIT (SELECT max_entries FROM requested))
        ORDER BY in_context, position LIMIT (SELECT max_entries FROM requested)) AS merged
"#
);

// The next track in playback order.
coven::read!(
    QueueFront,
    r#"
    SELECT front.*
    FROM @crate::tables::queue_reads::NextQueueEntries(requested: (SELECT 1)) AS front
"#
);

// The context lane's track after the playing one, while the lane reads in its
// own order and Up Next is empty; no row otherwise.
coven::read!(
    NextInOrder,
    r#"
    SELECT later.track_id
    FROM playback_queue AS queue
    CROSS JOIN playback_context AS later ON later.ordered > queue.ordered_cursor
    WHERE queue.shuffled = 0
      AND NOT EXISTS (SELECT 1 FROM playback_manual)
    ORDER BY later.ordered
    LIMIT 1
"#
);

// The queue's shuffle, source, flags and repeat mode in one row.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    CurrentQueueStatus,
    r#"
    SELECT shuffle.*, source.*, flags.*, queued.*
    FROM @crate::tables::queue_reads::QueueShuffle AS shuffle
    JOIN @crate::tables::queue_reads::QueueFlags AS flags ON 1
    JOIN @crate::tables::queue_reads::QueueRepeat AS queued ON 1
    LEFT JOIN @crate::tables::queue_reads::QueueSource AS source ON 1
"#
);

// The manual entries as the queue stores them.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ManualEntries,
    r#"
    SELECT manual.entry, manual.track_id
    FROM @crate::tables::queue_reads::ManualQueueEntries AS manual
    ORDER BY manual.position
"#
);

// The rows of Up Next, each at its place in the order it plays them.
coven::fragment!(
    UpNextOrdered { track_id: sql, place: sql },
    r#"
    SELECT manual.track_id, manual.position AS place
    FROM playback_manual AS manual
"#
);

// The context lane's rows after the playing one, each at its place in the
// queue's current order: the lane's own, or its shuffled order while shuffle is
// on. Each order is a half of its own, which finds its rows by that order's
// index and has none while the queue reads in the other. With no playing track
// the cursor is NULL and the fragment gives no rows.
coven::fragment!(
    UpcomingTracksOrdered { track_id: sql, place: sql },
    r#"
    SELECT lane.track_id, lane.ordered AS place
    FROM playback_context AS lane
    WHERE lane.ordered > (SELECT queue.ordered_cursor FROM playback_queue AS queue
                          WHERE queue.shuffled = 0)
    UNION ALL
    SELECT lane.track_id, lane.shuffled
    FROM playback_context AS lane
    WHERE lane.shuffled > (SELECT queue.shuffled_cursor FROM playback_queue AS queue
                           WHERE queue.shuffled = 1)
"#
);

// The tracks of Up Next from `anchor` to `target` in the order it plays them.
coven::read!(
    UpNextTrackRange(anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpNextOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that Up Next holds, in the order it plays them.
coven::read!(
    UpNextPickedTracks(picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpNextOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks after the playing one from `anchor` to `target` in the queue's order.
coven::read!(
    UpcomingTrackRange(anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpcomingTracksOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that come after the playing one, in the queue's order.
coven::read!(
    UpcomingPickedTracks(picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpcomingTracksOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

/// The tracks of Up Next from `anchor` to `target`, each once at its first
/// row, in the order the queue plays them.
pub async fn up_next_track_range(
    store: &Store,
    anchor: String,
    target: String,
) -> Result<Vec<String>, DbError> {
    let rows = store.read_rows(UpNextTrackRangeParams { anchor, target }).await?;
    Ok(rows.into_iter().map(|row| row.track_id).collect())
}

/// The tracks of `picked` that Up Next holds, in the order the queue plays
/// them.
pub async fn up_next_picked_tracks(
    store: &Store,
    picked: Vec<String>,
) -> Result<Vec<String>, DbError> {
    let picked = serde_json::json!(picked).to_string();
    let rows = store.read_rows(UpNextPickedTracksParams { picked }).await?;
    Ok(rows.into_iter().map(|row| row.track_id).collect())
}

/// The tracks of the context lane after the playing one from `anchor` to `target`, each once at its first
/// row, in the order the queue plays them.
pub async fn upcoming_track_range(
    store: &Store,
    anchor: String,
    target: String,
) -> Result<Vec<String>, DbError> {
    let rows = store.read_rows(UpcomingTrackRangeParams { anchor, target }).await?;
    Ok(rows.into_iter().map(|row| row.track_id).collect())
}

/// The tracks of `picked` that the context lane after the playing one holds, in the order the queue plays
/// them.
pub async fn upcoming_picked_tracks(
    store: &Store,
    picked: Vec<String>,
) -> Result<Vec<String>, DbError> {
    let picked = serde_json::json!(picked).to_string();
    let rows = store.read_rows(UpcomingPickedTracksParams { picked }).await?;
    Ok(rows.into_iter().map(|row| row.track_id).collect())
}

/// Follow the queue's shuffle, source, flags and repeat mode.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_queue_status(
    store: &Store,
) -> coven::LiveQuery<crate::QueueStatus, bae_store::DbError> {
    store.subscribe_row(CurrentQueueStatusParams {}).process(queue_status_of)
}

/// The queue as a test sees it now: its status and Up Next.
#[cfg(any(test, feature = "test-utils"))]
pub async fn queue_value(store: &Store) -> Result<crate::ResolvedQueueSnapshot, DbError> {
    store.read(|sql| queue_value_on(&sql)).await
}

/// The track that plays next, as the session's up-next list starts.
pub(super) fn queue_front_on(sql: &ReadContext<'_>) -> Result<Option<String>, DbError> {
    Ok(statement_optional(sql, &QueueFrontParams {})?.map(|row| row.front.track_id))
}

/// The track [`NextInOrder`] reads.
pub(super) fn next_in_order_on(sql: &ReadContext<'_>) -> Result<Option<String>, DbError> {
    Ok(statement_optional(sql, &NextInOrderParams {})?.map(|row| row.track_id))
}

/// The queue as one read sees it.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn queue_value_on(
    sql: &ReadContext<'_>,
) -> Result<crate::ResolvedQueueSnapshot, DbError> {
    Ok(crate::ResolvedQueueSnapshot {
        manual: statement_rows(sql, &ManualEntriesParams {})?
            .into_iter()
            .map(|row| QueueEntry { id: QueueEntryId::Manual(row.entry), track_id: row.track_id })
            .collect(),
        status: queue_status_on(sql)?,
    })
}

/// The queue's status as one read sees it.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn queue_status_on(sql: &ReadContext<'_>) -> Result<crate::QueueStatus, DbError> {
    queue_status_of(statement_row(sql, &CurrentQueueStatusParams {})?)
}

/// The queue's status as its row holds it.
#[cfg(any(test, feature = "test-utils"))]
fn queue_status_of(row: CurrentQueueStatusRow) -> Result<crate::QueueStatus, DbError> {
    let context = row.source.map(QueueSource::into_source).transpose()?;
    Ok(crate::QueueStatus {
        context,
        shuffled: row.shuffle.shuffled,
        repeat_mode: row.queued.into_mode(),
        has_next: row.flags.has_next,
        has_previous: row.flags.has_previous,
        is_empty: row.flags.is_empty,
    })
}

#[cfg(test)]
#[path = "queue_reads_tests.rs"]
mod tests;
