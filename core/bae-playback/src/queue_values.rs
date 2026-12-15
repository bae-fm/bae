//! Projections the queue tests read from the playback store.

/// The queue's source, shuffle, repeat and transport flags for tests.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueStatus {
    pub context: Option<crate::ContextSource>,
    /// Whether shuffle is on, which holds with no context too: the next play
    /// starts shuffled.
    pub shuffled: bool,
    pub repeat_mode: crate::RepeatMode,
    pub has_next: bool,
    pub has_previous: bool,
    /// How many entries Up Next holds.
    pub up_next_count: u32,
    /// Whether nothing is to play after the playing track: Up Next is empty
    /// and the context lane holds no track past its cursor.
    pub is_empty: bool,
}

/// The queue state and manual lane entries for tests.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedQueueSnapshot {
    pub manual: Vec<crate::QueueEntry>,
    pub status: QueueStatus,
}
