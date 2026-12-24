use std::collections::HashSet;

use tracing::warn;

use super::RepeatMode;
use crate::tables::{
    ContextFill, ContextFilled, ManualPlace, PlaybackQueueTables, PlaybackResumeRow,
};
use bae_store::DbError;
use bae_types::track_time::TrackTime;

mod context;
mod navigation;
pub use navigation::{NextEntry, PreviousAction};

/// What names a queued row to the screens and back. Every row of either lane
/// is an entry of its own — the same track queued twice is two entries, each
/// removable, reorderable and skippable on its own — numbered by the queue
/// tables, which never use a number twice.
///
/// Its text, the id the screens carry, is `m` for Up Next or `c` for the
/// context lane, then the entry number.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueueEntryId {
    Manual(i64),
    Context(i64),
}

/// One of the queue's two lanes as the screens show it: Up Next with all its
/// rows, or the context lane with the rows after its playing track, in the
/// order the screens list them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueueLane {
    Manual,
    Context,
}

/// The place between two rows of a lane where a reorder puts its entry, named
/// by the entries of the rows beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueueGap {
    /// Above this entry. The gap names no entry above it.
    Above(QueueEntryId),
    /// Below this entry. The gap names no entry below it.
    Below(QueueEntryId),
    Between {
        above: QueueEntryId,
        below: QueueEntryId,
    },
}

impl QueueGap {
    /// The entry the gap names above it, and the one it names below it.
    pub(crate) fn entries(&self) -> (Option<&QueueEntryId>, Option<&QueueEntryId>) {
        match self {
            Self::Above(below) => (None, Some(below)),
            Self::Below(above) => (Some(above), None),
            Self::Between { above, below } => (Some(above), Some(below)),
        }
    }
}

impl std::str::FromStr for QueueEntryId {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (lane, entry): (fn(i64) -> QueueEntryId, &str) =
            if let Some(entry) = value.strip_prefix('m') {
                (QueueEntryId::Manual, entry)
            } else if let Some(entry) = value.strip_prefix('c') {
                (QueueEntryId::Context, entry)
            } else {
                return Err(format!("{value:?} is not a queue entry id"));
            };
        entry.parse().map(lane).map_err(|e| format!("{value:?} names no queue entry: {e}"))
    }
}

impl std::fmt::Display for QueueEntryId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueueEntryId::Manual(entry) => write!(f, "m{entry}"),
            QueueEntryId::Context(entry) => write!(f, "c{entry}"),
        }
    }
}

/// One queued instance: its entry id and the track it plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry {
    pub id: QueueEntryId,
    pub track_id: String,
}

/// The playback service's queue: the queue tables, which hold both lanes and
/// where the context lane stands, and the entry playing now, which may have
/// left the tables (a drained Up Next entry, or a track played on its own).
/// The service is the tables' only writer, so the repeat mode it keeps here is
/// the one they hold.
pub struct PlaybackQueue {
    tables: PlaybackQueueTables,
    current: Option<QueueEntry>,
    repeat: RepeatMode,
}

impl PlaybackQueue {
    /// The queue over `tables`, with nothing playing and repeat off: what an
    /// opened library's tables hold until the service takes up what they hold.
    pub fn new(tables: PlaybackQueueTables) -> Self {
        Self { tables, current: None, repeat: RepeatMode::Off }
    }

    /// Take up how the tables say the queue repeats.
    pub fn take_up_repeat(&mut self, repeat: RepeatMode) {
        self.repeat = repeat;
    }

    /// Play `current` again, the entry the resume row recorded.
    pub fn take_up_current(&mut self, current: Option<QueueEntry>) {
        self.current = current;
    }

    /// Record that this queue is playing its current entry, `position_ms`
    /// into it, in the device-local resume row.
    pub async fn save_playback_state(&self, position_ms: Option<u64>) -> Result<(), DbError> {
        self.tables
            .save_playback_state(&PlaybackResumeRow { current: self.current.clone(), position_ms })
            .await
    }

    /// Forget what the resume row recorded: nothing is playing.
    pub async fn clear_playback_state(&self) -> Result<(), DbError> {
        self.tables.clear_playback_state().await
    }

    // -- Up Next ---------------------------------------------------------------

    /// Add tracks to the end of Up Next, in the list's order; how many the
    /// library held.
    pub async fn add_to_queue(
        &mut self,
        tracks: impl Into<bae_records::TrackList>,
    ) -> Result<usize, DbError> {
        self.tables.add_manual(tracks, ManualPlace::End).await
    }

    /// Add tracks to the front of Up Next (play next), in the list's order.
    pub async fn add_next(
        &mut self,
        tracks: impl Into<bae_records::TrackList>,
    ) -> Result<usize, DbError> {
        self.tables.add_manual(tracks, ManualPlace::Front).await
    }

    /// Insert tracks before the Up Next entry at `index`.
    pub async fn insert_at(
        &mut self,
        index: usize,
        track_ids: Vec<String>,
    ) -> Result<usize, DbError> {
        self.tables.add_manual(track_ids, ManualPlace::At(index)).await
    }

    /// Empty Up next ("Clear up next"). The context lane is untouched.
    pub async fn clear_up_next(&mut self) -> Result<(), DbError> {
        self.tables.clear_manual().await
    }

    // -- Entries in either lane ------------------------------------------------

    /// Take the entry out of whichever lane holds it. Removing the entry
    /// playing clears `current`. An unknown id logs and returns `None`.
    pub async fn remove(&mut self, id: QueueEntryId) -> Result<Option<QueueEntry>, DbError> {
        let removed = self.tables.remove(id.clone()).await?;
        match &removed {
            Some(removed) => {
                if self.current.as_ref().is_some_and(|c| c.id == removed.id) {
                    self.current = None;
                }
            }
            None => warn!("remove: queue entry id not found: {id}"),
        }
        Ok(removed)
    }

    /// Move the entry `id` to `gap` among its lane's rows as the screens show
    /// them. Returns the place the entry had among those rows, none when it
    /// did not move; `PlaybackQueueTables::reorder` logs why.
    pub async fn reorder(
        &mut self,
        id: QueueEntryId,
        gap: QueueGap,
    ) -> Result<Option<u64>, DbError> {
        self.tables.reorder(id, gap).await
    }

    /// Make the entry current: an Up Next entry drains the ones ahead of it, a
    /// context entry becomes the lane's playing track. An unknown id logs and
    /// returns `None`.
    pub async fn skip_to(&mut self, id: QueueEntryId) -> Result<Option<QueueEntry>, DbError> {
        let entry = self.tables.skip_to(id.clone()).await?;
        match &entry {
            Some(entry) => self.current = Some(entry.clone()),
            None => warn!("skip_to: queue entry id not found: {id}"),
        }
        Ok(entry)
    }

    /// The library deleted `track_ids`, and with them their rows of the
    /// tables. Forget the current entry when its track is one; whether it was.
    pub fn forget_deleted_current(&mut self, track_ids: &HashSet<String>) -> bool {
        let deleted =
            self.current.as_ref().is_some_and(|current| track_ids.contains(&current.track_id));
        if deleted {
            self.current = None;
        }
        deleted
    }

    pub fn current(&self) -> Option<&QueueEntry> {
        self.current.as_ref()
    }

    pub fn current_track_id(&self) -> Option<&str> {
        self.current.as_ref().map(|e| e.track_id.as_str())
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
