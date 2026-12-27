//! How the queue repeats, its lanes and what its context lane plays from.

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRepeatMode {
    Off,
    Track,
    Context,
}

mirror_enum! {
    BridgeRepeatMode = bae_playback::RepeatMode,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Off, Track, Context },
}

/// The mode a repeat button steps to next. Playback only accepts an absolute
/// mode, so the button computes its target from the one it renders — but which
/// mode follows which is core's answer, not each app's.
#[uniffi::export]
pub fn bridge_next_repeat_mode(mode: BridgeRepeatMode) -> BridgeRepeatMode {
    BridgeRepeatMode::from_core(mode.into_core().next())
}

/// One of the queue's two lanes as the screens show it: Up Next with all its
/// rows, or the context lane with the rows after the playing track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BridgeQueueLane {
    Manual,
    Context,
}

/// A row of the upcoming list: an entry of what's playing from, and the play
/// that filled it. Another play has another number.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeUpcomingEntry {
    pub play: i64,
    pub entry: crate::BridgeQueueEntry,
}

/// Up Next: how many entries it has, and each of them in the order the queue
/// plays them.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeUpNext {
    pub count: u32,
    pub entries: Vec<crate::BridgeQueueEntry>,
}

/// The place between two rows of a lane where a reorder puts its entry, named
/// by the entries of the rows beside it. Mirrors `bae_playback::QueueGap`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueGap {
    /// Above this entry. The gap names no entry above it.
    Above {
        entry_id: String,
    },
    /// Below this entry. The gap names no entry below it.
    Below {
        entry_id: String,
    },
    Between {
        above: String,
        below: String,
    },
}

/// The gap between the row of the entry `above` and the row of the entry
/// `below`, each none where the screen has no entry on that side: none with
/// neither, which names no place.
#[uniffi::export]
pub fn bridge_queue_gap(above: Option<String>, below: Option<String>) -> Option<BridgeQueueGap> {
    match (above, below) {
        (Some(above), Some(below)) => Some(BridgeQueueGap::Between { above, below }),
        (Some(above), None) => Some(BridgeQueueGap::Below { entry_id: above }),
        (None, Some(below)) => Some(BridgeQueueGap::Above { entry_id: below }),
        (None, None) => None,
    }
}

/// Which kind of source the context plays from, so the UI labels the section
/// (a release's "Playing from", a list of tracks, or the whole library). A
/// single- or multi-release source is both `Release` here — the queue pane's
/// "Playing from" title is the same for one album or several. A single
/// release's id stays in core (the UI labels by kind, not by id here).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaybackSourceKind {
    Release,
    Tracks,
    Library,
}

impl BridgePlaybackSourceKind {
    pub(crate) fn from_core(source: &bae_playback::ContextSource) -> Self {
        match source {
            bae_playback::ContextSource::Release(_) | bae_playback::ContextSource::Releases => {
                Self::Release
            }
            bae_playback::ContextSource::Tracks => Self::Tracks,
            bae_playback::ContextSource::Library => Self::Library,
        }
    }
}

/// Where one lane's entries are among the rows of the queue's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeQueueLaneRows {
    /// The row of the lane's first entry.
    pub start: u32,
    /// How many entries the lane has.
    pub count: u32,
}

impl BridgeQueueLaneRows {
    /// The lane's gap nearest to the gap before the table row `row`, and the
    /// table row that the lane's gap is above.
    fn gap_nearest(self, row: u32) -> (u32, u32) {
        let gap = row.saturating_sub(self.start).min(self.count);
        (gap, self.start + gap)
    }
}

/// Where each lane's entries are among the rows of the queue's table: Up
/// Next's heading and entries, then the context lane's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeQueueLayout {
    pub manual: BridgeQueueLaneRows,
    /// `None` without a context lane.
    pub context: Option<BridgeQueueLaneRows>,
}

/// What a drag over the queue carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueuePayload {
    /// A row of a lane.
    Entry { lane: BridgeQueueLane },
    /// Tracks, or albums that core orders, dragged from elsewhere in bae.
    Tracks,
}

/// The row of the queue's table under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeQueueRowUnderPointer {
    pub row: u32,
    /// The share of the row's height that is above the pointer.
    pub share_above: f64,
}

/// What a drag over the queue does if it is dropped where the pointer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueDrop {
    /// Move a row of `lane` to the gap before the lane's place `gap`.
    Reorder {
        lane: BridgeQueueLane,
        gap: u32,
        /// The table row that the drop line goes above.
        line: u32,
    },
    /// Put tracks in Up Next before its place `gap`.
    Insert {
        gap: u32,
        /// The table row that the drop line goes above.
        line: u32,
    },
}

/// What `payload` does dropped with the pointer on `under_pointer`, or below
/// the last row without one; `None` when the drop goes nowhere.
///
/// The gap is above the row while the pointer is above the row's middle, and
/// below the row from the middle on. While a move of an Up Next row is out, Up
/// Next takes no tracks: its rows may not be the stored ones, so a place among
/// them names no place in Up Next.
#[uniffi::export]
pub fn bridge_queue_drop(
    layout: BridgeQueueLayout,
    payload: BridgeQueuePayload,
    under_pointer: Option<BridgeQueueRowUnderPointer>,
    up_next_move_out: bool,
) -> Option<BridgeQueueDrop> {
    let manual = layout.manual;
    let manual_end = manual.start + manual.count;
    // The table row before whose gap the pointer is. Below the last row that is
    // the row after the last lane's entries.
    let proposed = match under_pointer {
        Some(under) => under.row + u32::from(under.share_above >= 0.5),
        None => layout.context.map_or(manual_end, |context| context.start + context.count),
    };
    let insert = || {
        let (gap, line) = manual.gap_nearest(proposed);
        (!up_next_move_out).then_some(BridgeQueueDrop::Insert { gap, line })
    };
    match payload {
        BridgeQueuePayload::Tracks if proposed <= manual_end => insert(),
        BridgeQueuePayload::Tracks => None,
        BridgeQueuePayload::Entry { lane: BridgeQueueLane::Context } if proposed <= manual_end => {
            insert()
        }
        BridgeQueuePayload::Entry { lane } => {
            let rows = match lane {
                BridgeQueueLane::Manual => Some(manual),
                BridgeQueueLane::Context => layout.context,
            }?;
            let (gap, line) = rows.gap_nearest(proposed);
            Some(BridgeQueueDrop::Reorder { lane, gap, line })
        }
    }
}

/// The gap that a drop of the entry `entry_id` names between the row of the
/// entry `above` and the row of the entry `below`, as `bridge_queue_gap` takes
/// them. `None` when the drop moves nothing: a side is the dragged entry's own,
/// or neither side is read.
#[uniffi::export]
pub fn bridge_queue_move_gap(
    entry_id: String,
    above: Option<String>,
    below: Option<String>,
) -> Option<BridgeQueueGap> {
    let dragged = Some(&entry_id);
    if above.as_ref() == dragged || below.as_ref() == dragged {
        return None;
    }
    bridge_queue_gap(above, below)
}
