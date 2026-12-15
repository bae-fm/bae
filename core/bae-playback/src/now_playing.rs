//! The track playback has prepared, and test projections of the playing track.

pub use bae_records::TrackDisplay;

/// The playing track as the playback service knows it: which track, and the
/// duration its prepared audio plays for — `None` when its length is unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayingTrack {
    pub track_id: String,
    pub duration_ms: Option<u64>,
}

/// Playback's stored state, level, destination and failure for tests of its writes.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlayingValues {
    pub state: crate::PlaybackState,
    pub volume: f32,
    pub is_muted: bool,
    pub remote: crate::RemotePlayback,
    pub failure: Option<crate::PlaybackErrorReason>,
}
