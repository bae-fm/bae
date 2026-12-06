//! The queue screens' reads of the playback queue tables: the queue status,
//! with what the context lane plays from, shuffle, repeat and whether the
//! transport can step either way, Up Next whole, and the head of what plays
//! next as a system media session lists it, with the fragments they are
//! composed of. The `queue_upcoming` module reads the context lane's
//! upcoming tracks as a list for the queue screens.

use super::*;
use crate::{ContextSource, QueueItem, RepeatMode};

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
    pub(super) fn into_mode(self) -> RepeatMode {
        self.repeat
    }
}

// The queue's head: whether shuffle is on, and what the context lane plays
// from, with the title of its album when it plays one release.
coven::fragment!(
    QueueHead { shuffled: bool },
    r#"
    SELECT queue.shuffled, queue.source_kind, queue.source_release_id,
           source_release.*, source_album.*
    FROM playback_queue AS queue
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS source_release
           ON source_release.release_id = queue.source_release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS source_album
           ON source_album.album_id = source_release.album_id
"#
);

impl QueueHead {
    /// Whether shuffle is on, and what the context lane plays from. The
    /// table's CHECK keeps `source_kind` NULL exactly when the queue has no
    /// cursor, so a queue with a source kind has a context.
    fn into_parts(self) -> Result<(bool, Option<crate::ResolvedContext>), DbError> {
        let release_id = self.source_release_id;
        let context = match self.source_kind {
            Some(kind) => Some(crate::ResolvedContext {
                source: ContextSource::from_columns(&kind, release_id.clone()).map_err(
                    |_unwritten| {
                        DbError::unreadable(
                            "playback_queue.source_kind and source_release_id",
                            (&kind, &release_id),
                        )
                    },
                )?,
                source_title: self.source_album.map(|album| album.into_title()),
            }),
            None => None,
        };
        Ok((self.shuffled, context))
    }
}

// Whether the transport can step either way, how many entries Up Next holds,
// and whether nothing is to play after the playing track. The playing track
// is the one at the lane's cursor, in shuffled order when shuffle is on and in
// list order otherwise; with no cursor, no track comes before or after it.
// `follows` is true when a track plays after the playing track: a track in Up
// Next, or a track in the context lane past its cursor. `has_next` is true
// when `follows` is true or repeat is on, and `is_empty` is true when
// `follows` is false.
coven::fragment!(
    QueueFlags { has_next: bool, has_previous: bool, up_next_count: u32, is_empty: bool },
    r#"
    WITH flagged AS (
        SELECT queue.repeat,
               EXISTS (SELECT 1 FROM playback_manual)
               OR EXISTS (SELECT 1 FROM playback_context AS later
                          WHERE CASE queue.shuffled
                                    WHEN 1 THEN later.shuffled ELSE later.ordered END
                                > CASE queue.shuffled
                                    WHEN 1 THEN queue.shuffled_cursor
                                    ELSE queue.ordered_cursor END) AS follows,
               EXISTS (SELECT 1 FROM playback_context AS earlier
                       WHERE CASE queue.shuffled
                                 WHEN 1 THEN earlier.shuffled ELSE earlier.ordered END
                             < CASE queue.shuffled
                                 WHEN 1 THEN queue.shuffled_cursor
                                 ELSE queue.ordered_cursor END) AS before,
               (SELECT COUNT(*) FROM playback_manual) AS up_next_count
        FROM playback_queue AS queue)
    SELECT flagged.repeat <> 'off' OR flagged.follows AS has_next,
           flagged.before AS has_previous,
           flagged.up_next_count AS up_next_count,
           NOT flagged.follows AS is_empty
    FROM flagged
"#
);

// The rows of a lane that `lane_rows` gives, each with its track as a list
// shows it and how the library shows track ratings: the entry's id, which is `QueueEntryId`'s text ('m' for Up
// Next or 'c' for the context lane, then the entry number), the track and the
// place the rows are in order by.
coven::fragment!(
    QueueItems
    with lane_rows(entry TEXT, track_id TEXT, position INTEGER)
    { entry: String, position: i64 },
    r#"
    SELECT queued.entry, queued.position, systems.*,
           queued_track.*
    FROM lane_rows AS queued
    JOIN @bae_records::records::track_display::ListedTracks(stars: @bae_members::profiles::fragments::OwnTrackStars) AS queued_track
      ON queued_track.listed_track_id = queued.track_id
    JOIN @bae_members::profiles::rating_systems::LibraryRatingSystems AS systems ON 1
"#
);

/// The queue row of the entry `entry_id`, which plays the track `listed`
/// reads, its rating shown under `system`, as the queue screens show it.
pub(super) fn queue_item(
    entry_id: String,
    listed: bae_records::records::track_display::ListedTracks,
    system: bae_members::profiles::RatingSystem,
) -> Result<QueueItem, DbError> {
    Ok(QueueItem { entry_id, track: bae_members::profiles::ListedTrack::of_row(listed, system)? })
}

// The rows of the session's up-next list, at most `:limit`: the Up Next rows,
// then the context lane's rows after the playing track in the queue's current
// order, numbered in that order. Each part reads at most `:limit` rows through
// the index of its order, from where the part starts. The fragment has one
// context part for each order, and each reads its cursor from the queue row
// only while the queue reads in that order, so the other part reads no rows.
coven::fragment!(
    SessionUpNext(limit: i64) { entry: String, track_id: String, position: i64 },
    r#"
    SELECT merged.entry, merged.track_id,
           ROW_NUMBER() OVER (ORDER BY merged.part, merged.place) AS position
    FROM (
        SELECT * FROM (
            SELECT 'm' || manual.entry AS entry, manual.track_id, 0 AS part,
                   manual.position AS place
            FROM playback_manual AS manual
            ORDER BY manual.position LIMIT :limit)
        UNION ALL SELECT * FROM (
            SELECT 'c' || lane.entry, lane.track_id, 1, lane.ordered
            FROM playback_context AS lane
            WHERE lane.ordered > (SELECT queue.ordered_cursor FROM playback_queue AS queue
                                  WHERE queue.shuffled = 0)
            ORDER BY lane.ordered LIMIT :limit)
        UNION ALL SELECT * FROM (
            SELECT 'c' || lane.entry, lane.track_id, 1, lane.shuffled
            FROM playback_context AS lane
            WHERE lane.shuffled > (SELECT queue.shuffled_cursor FROM playback_queue AS queue
                                   WHERE queue.shuffled = 1)
            ORDER BY lane.shuffled LIMIT :limit)
        ORDER BY part, place LIMIT :limit) AS merged
"#
);

// The first row of the session's up-next list: the track that plays next.
coven::read!(
    writer QueueFront(limit: i64),
    r#"
    SELECT front.*
    FROM @crate::tables::queue_reads::SessionUpNext(limit: :limit) AS front
"#
);

// The context lane's track after the playing one, while the lane reads in its
// own order and Up Next is empty; no row otherwise.
coven::read!(
    writer NextInOrder,
    r#"
    SELECT later.track_id
    FROM playback_queue AS queue
    JOIN playback_context AS later ON later.ordered > queue.ordered_cursor
    WHERE queue.shuffled = 0
      AND NOT EXISTS (SELECT 1 FROM playback_manual)
    ORDER BY later.ordered
    LIMIT 1
"#
);

// The queue's status as its screens show it: one row, with the head's shuffle
// and what the context lane plays from, the flags, and how the queue repeats.
coven::read!(
    writer CurrentQueueStatus,
    r#"
    SELECT head.*, flags.*, queued.*
    FROM @crate::tables::queue_reads::QueueHead AS head
    JOIN @crate::tables::queue_reads::QueueFlags AS flags ON 1
    JOIN @crate::tables::queue_reads::QueueRepeat AS queued ON 1
"#
);

// Up Next as its screens show it: a row for each entry, in order.
coven::read!(
    writer UpNextItems,
    r#"
    SELECT item.*
    FROM @crate::tables::queue_reads::QueueItems(
        lane_rows: (SELECT 'm' || manual.entry, manual.track_id, manual.position
                    FROM playback_manual AS manual)) AS item
    ORDER BY item.position
"#
);

// The session's up-next list, each row with its track.
coven::read!(
    writer SessionUpNextItems(limit: i64),
    r#"
    SELECT item.*
    FROM @crate::tables::queue_reads::QueueItems(
        lane_rows: @crate::tables::queue_reads::SessionUpNext(limit: :limit)) AS item
    ORDER BY item.position
"#
);

// The rows of Up Next numbered from 1 in the order it plays them.
coven::fragment!(
    UpNextOrdered { track_id: String, place: i64 },
    r#"
    SELECT manual.track_id, ROW_NUMBER() OVER (ORDER BY manual.position) AS place
    FROM playback_manual AS manual
"#
);

// The context lane's rows after the playing one numbered from 1 in the queue's
// current order: the lane's own, or its shuffled order while shuffle is on.
// With no playing track the cursor is NULL and the fragment gives no rows.
coven::fragment!(
    UpcomingTracksOrdered { track_id: String, place: i64 },
    r#"
    SELECT lane.track_id,
           ROW_NUMBER() OVER (ORDER BY CASE queue.shuffled
                                         WHEN 1 THEN lane.shuffled ELSE lane.ordered END) AS place
    FROM playback_queue AS queue
    JOIN playback_context AS lane
      ON CASE queue.shuffled WHEN 1 THEN lane.shuffled ELSE lane.ordered END
       > CASE queue.shuffled WHEN 1 THEN queue.shuffled_cursor ELSE queue.ordered_cursor END
"#
);

// The tracks of Up Next from `anchor` to `target` in the order it plays them.
coven::read!(
    writer UpNextTrackRange(anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpNextOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that Up Next holds, in the order it plays them.
coven::read!(
    writer UpNextPickedTracks(picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpNextOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks after the playing one from `anchor` to `target` in the queue's order.
coven::read!(
    writer UpcomingTrackRange(anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::tables::queue_reads::UpcomingTracksOrdered AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that come after the playing one, in the queue's order.
coven::read!(
    writer UpcomingPickedTracks(picked: String) { track_id: String },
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

/// Follow the queue's status as its screens show it: what the context lane
/// plays from, shuffle, repeat, and whether the transport can step either way.
pub fn subscribe_queue_status(
    store: &Store,
) -> coven::LiveQuery<crate::QueueStatus, bae_store::DbError> {
    store.subscribe_row(CurrentQueueStatusParams {}).process(queue_status_of)
}

/// Follow Up Next as its screens show it: each entry with its track, in order.
pub fn subscribe_up_next(store: &Store) -> coven::LiveQuery<Vec<QueueItem>, bae_store::DbError> {
    store.subscribe(UpNextItemsParams {}).process(up_next_of)
}

/// The queue as a test sees it now: its status and Up Next.
#[cfg(any(test, feature = "test-utils"))]
pub async fn queue_value(store: &Store) -> Result<crate::ResolvedQueueSnapshot, DbError> {
    store.read(|sql| queue_value_on(&sql)).await
}

/// Follow the tracks after the playing one as a system media session lists
/// them: the Up Next tracks, then the context lane's tracks after the playing
/// one in the lane's current order, at most `limit` in all. The statement
/// reads each lane through the index of its order, so coven reruns it for a
/// write among the rows it read.
pub fn subscribe_session_up_next(
    store: &Store,
    limit: u64,
) -> coven::LiveQuery<Vec<QueueItem>, bae_store::DbError> {
    store.subscribe(session_up_next_read(limit)).process(session_up_next_of)
}

/// The read of the first `limit` tracks a system media session lists.
fn session_up_next_read(limit: u64) -> SessionUpNextItemsParams {
    SessionUpNextItemsParams { limit: bae_store::list_windows::sql_bound(limit) }
}

/// The tracks a system media session lists, as their read returns them.
fn session_up_next_of(rows: Vec<SessionUpNextItemsRow>) -> Result<Vec<QueueItem>, DbError> {
    rows.into_iter()
        .map(|row| {
            queue_item(row.item.entry, row.item.queued_track, row.item.systems.track_system()?)
        })
        .collect()
}

/// The track that plays next, as the session's up-next list starts.
pub(super) fn queue_front_on(sql: &ReadContext<'_>) -> Result<Option<String>, DbError> {
    Ok(statement_optional(sql, &QueueFrontParams { limit: 1 })?.map(|row| row.front.track_id))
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
        manual: up_next_of(statement_rows(sql, &UpNextItemsParams {})?)?,
        status: queue_status_on(sql)?,
    })
}

/// The queue's status as one read sees it.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn queue_status_on(sql: &ReadContext<'_>) -> Result<crate::QueueStatus, DbError> {
    queue_status_of(statement_row(sql, &CurrentQueueStatusParams {})?)
}

/// The queue's status as its row holds it.
fn queue_status_of(row: CurrentQueueStatusRow) -> Result<crate::QueueStatus, DbError> {
    let (shuffled, context) = row.head.into_parts()?;
    Ok(crate::QueueStatus {
        context,
        shuffled,
        repeat_mode: row.queued.into_mode(),
        has_next: row.flags.has_next,
        has_previous: row.flags.has_previous,
        up_next_count: row.flags.up_next_count,
        is_empty: row.flags.is_empty,
    })
}

/// Up Next as its rows hold it.
fn up_next_of(rows: Vec<UpNextItemsRow>) -> Result<Vec<QueueItem>, DbError> {
    rows.into_iter()
        .map(|row| {
            queue_item(row.item.entry, row.item.queued_track, row.item.systems.track_system()?)
        })
        .collect()
}

#[cfg(test)]
#[path = "queue_reads_tests.rs"]
mod tests;
