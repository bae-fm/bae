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
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueLane {
    Manual,
    Context,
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
