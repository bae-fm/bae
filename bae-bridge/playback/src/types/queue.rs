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
/// Mirrors `bae_playback::QueueLane`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueLane {
    Manual,
    Context,
}

mirror_enum! {
    BridgeQueueLane = bae_playback::QueueLane,
    into_core: pub(crate) fn,
    variants: { Manual, Context },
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
