//! Resolved types for the playback queue — the display-ready shapes the bridge
//! carries, read from the queue tables.

/// Display-ready queue entry. `entry_id` is unique across both lanes, so the UI
/// keys each row on a stable identity even when the queue holds a track twice.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueItem {
    pub entry_id: String,
    pub track: bae_members::profiles::ListedTrack,
}

/// The context lane resolved for display: what it plays from (so the UI labels
/// the section — a release vs the library). Its tracks are the upcoming list (`tables::subscribe_upcoming_window`).
/// Carried separately from the manual lane so each UI renders the two as
/// distinct sections.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedContext {
    pub source: crate::ContextSource,
    /// The display title of what the context plays from — the album title when
    /// the source is a single release, `None` for a multi-release source or the
    /// whole library (those label themselves by kind alone).
    pub source_title: Option<String>,
}

/// What the queue's screens show of its state apart from the Up Next rows:
/// what the context lane plays from, shuffle and repeat, and whether the
/// transport can step either way.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueStatus {
    pub context: Option<ResolvedContext>,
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

/// The queue as a test sees it: the status read and the Up Next read together.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedQueueSnapshot {
    pub manual: Vec<QueueItem>,
    pub status: QueueStatus,
}
