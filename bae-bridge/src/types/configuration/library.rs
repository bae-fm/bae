use super::super::*;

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

/// A storage setup that ended undone, and why: its line says storage isn't
/// set up and to set it up again.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeUndoneStorageSetup {
    /// Which setup it was, for dismissing it.
    pub operation: i64,
    pub error: BridgeError,
}
