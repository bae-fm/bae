//! Queue status and the entries the apps and the system media session list.

use crate::types::{BridgePlaybackSourceKind, BridgeRepeatMode, BridgeUpNext};
use bae_playback::tables::queue_reads::{QueueRepeat, QueueSource};
use bae_playback::QueueEntryId;
use bae_store::{exactly_one, DbError, Store};

// One source for the context lane, with an album title for a single release.
coven::fragment!(
    ShownContext { source_title: Option<String> }
    record BridgePlaybackContext {
        kind: crate::types::BridgePlaybackSourceKind =
            crate::reads::queue::source_kind(source)?,
        source_title,
    },
    r#"
    SELECT album.title AS source_title, source.*
    FROM @bae_playback::tables::queue_reads::QueueSource AS source
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
           ON release.release_id = source.source_release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = release.album_id
"#
);

// The queue's state apart from the rows of its lanes.
coven::read!(
    QueueStatus { shuffled: bool, has_next: bool, has_previous: bool, is_empty: bool }
    record Option<BridgeQueueStatus> {
        context,
        shuffled,
        repeat_mode: crate::types::BridgeRepeatMode = crate::reads::queue::repeat(mode),
        has_next,
        has_previous,
        is_empty,
    },
    r#"
    SELECT shuffle.shuffled, flags.has_next, flags.has_previous, flags.is_empty,
           context.*, mode.*
    FROM @bae_playback::tables::queue_reads::QueueShuffle AS shuffle
    JOIN @bae_playback::tables::queue_reads::QueueFlags AS flags ON 1
    JOIN @bae_playback::tables::queue_reads::QueueRepeat AS mode ON 1
    LEFT JOIN @crate::reads::queue::ShownContext AS context ON 1
"#
);

fn source_kind(source: QueueSource) -> Result<BridgePlaybackSourceKind, DbError> {
    Ok(BridgePlaybackSourceKind::from_core(&source.into_source()?))
}

fn repeat(mode: QueueRepeat) -> BridgeRepeatMode {
    BridgeRepeatMode::from_core(mode.into_mode())
}

// An entry's id includes its lane, so two entries can play the same track
// without sharing a row id. CROSS JOIN has SQLite read the lane's rows in their
// order and then each one's track, so a window stops at its last row.
coven::fragment!(
    ShownQueueEntry
    with lane_rows(entry INTEGER, track_id TEXT, position INTEGER, in_context INTEGER)
    { entry: i64, position: sql, in_context: bool }
    record BridgeQueueEntry {
        entry_id: String = crate::reads::queue::entry_id(entry, in_context),
        track,
    },
    r#"
    SELECT lane.entry, lane.in_context, lane.position, track.*
    FROM lane_rows AS lane
    CROSS JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS track
      ON track.listed_track_id = lane.track_id
"#
);

fn entry_id(entry: i64, in_context: bool) -> String {
    if in_context { QueueEntryId::Context(entry) } else { QueueEntryId::Manual(entry) }.to_string()
}

// Every entry in the manual lane, in queue order.
coven::read!(
    UpNext,
    r#"
    SELECT item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: (SELECT manual.entry, manual.track_id, manual.position, 0 AS in_context
                    FROM @bae_playback::tables::queue_reads::ManualQueueEntries AS manual)) AS item
    ORDER BY item.position
"#
);

// How many entries the manual lane has.
coven::read!(
    UpNextCount { count: u32 },
    r#"
    SELECT COUNT(*) AS count
    FROM @bae_playback::tables::queue_reads::ManualQueueEntries AS manual
"#
);

// The system media session lists Up Next, then the tracks after the playing
// one, up to the requested limit.
coven::read!(
    SessionUpNext(limit: u32),
    r#"
    SELECT item.*
    FROM @crate::reads::queue::ShownQueueEntry(
        lane_rows: @bae_playback::tables::queue_reads::NextQueueEntries(
            requested: (SELECT :limit))) AS item
    ORDER BY item.in_context, item.position
"#
);

pub(crate) fn subscribe_queue_status(
    store: &Store,
) -> coven::LiveQuery<BridgeQueueStatus, DbError> {
    store.subscribe(QueueStatusParams {}).process(|rows| {
        Ok(QueueStatusRow::records(rows)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?)
    })
}

/// Up Next's entries and their count, over one snapshot, so that a screen
/// shows both from the same moment.
pub(crate) fn subscribe_up_next(store: &Store) -> coven::LiveQuery<BridgeUpNext, DbError> {
    store.subscribe(coven::Both(UpNextParams {}, UpNextCountParams {})).process(up_next_of)
}

fn up_next_of(
    (entries, count): (Vec<UpNextRow>, Vec<UpNextCountRow>),
) -> Result<BridgeUpNext, DbError> {
    let count = exactly_one::<UpNextCountParams, _>(count)?.count;
    let entries = entries.into_iter().map(|row| row.item.record()).collect::<Result<_, _>>()?;
    Ok(BridgeUpNext { count, entries })
}

pub(crate) fn subscribe_session_up_next(
    store: &Store,
    limit: u32,
) -> coven::LiveQuery<Vec<BridgeQueueEntry>, DbError> {
    store
        .subscribe(SessionUpNextParams { limit })
        .process(|rows| rows.into_iter().map(|row| Ok(row.item.record()?)).collect())
}
