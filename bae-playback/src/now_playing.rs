//! What the apps' playback screens show of the track the playback row names:
//! the playback service's [`PlayingTrack`] or the id of the track it loads,
//! with the library's current [`TrackDisplay`] for it.
//! [`NowPlayingDisplay::of`] marks the track removed when the library no
//! longer holds it.

pub use bae_records::TrackDisplay;

/// The playing track as the playback service knows it: which track, and the
/// duration its prepared audio plays for — `None` when its length is unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayingTrack {
    pub track_id: String,
    pub duration_ms: Option<u64>,
}

/// What the apps' playback screens show of the track the playback row names:
/// the track as the library lists it now, with this person's rating of it, or
/// that the library no longer holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum NowPlayingDisplay {
    Library {
        track: bae_members::profiles::ListedTrack,
    },
    /// The library no longer holds the track: the person deleted it from the
    /// library, and playback has not yet moved to another track.
    Removed,
}

impl NowPlayingDisplay {
    /// The track as the library lists it when the library holds it, and
    /// `Removed` when it read none.
    pub fn of(track: Option<bae_members::profiles::ListedTrack>) -> Self {
        track.map_or(Self::Removed, |track| Self::Library { track })
    }
}

/// A track the playback row names, as the apps' playback screens show it.
/// `Track` is what playback knows of it: the prepared [`PlayingTrack`], or
/// the track's id alone while playback has not yet prepared it.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlayingTrack<Track = PlayingTrack> {
    pub track: Track,
    pub display: NowPlayingDisplay,
}

/// What playback surfaces show, read from the device's `playback_now` row:
/// the service's values with the current display of the track the row names,
/// and why playback last failed. The queue's repeat mode is part of the queue
/// status, and the preview player's state is its own read.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlayingValues {
    pub state: crate::PlaybackState<NowPlayingTrack, NowPlayingTrack<String>>,
    pub volume: f32,
    pub is_muted: bool,
    /// Where playback is going: this device's own output, a remote renderer,
    /// or back here after the link to a renderer was lost.
    pub remote: crate::RemotePlayback,
    /// Why playback last failed; `None` once playback plays again or the
    /// person dismisses the failure notice.
    pub failure: Option<crate::PlaybackErrorReason>,
}

/// What the system's media controls show, which core decides so that one
/// value says whether the library's playback or a preview owns them. Where in
/// the track it is comes from the playback timeline.
#[derive(Debug, Clone, PartialEq)]
pub enum MediaControlPlayback {
    /// The library playback, in the state the playing track is in.
    Library {
        state: crate::PlaybackState<NowPlayingTrack, NowPlayingTrack<String>>,
    },
    Preview {
        target: bae_track_audio::PreviewTarget,
        duration_ms: u64,
        is_playing: bool,
    },
}
