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
/// the library's current display of it and this person's rating of it, or
/// that the library no longer holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum NowPlayingDisplay {
    Library {
        display: TrackDisplay,
        /// This person's rating of the track under the library's rating
        /// system for tracks.
        rating: bae_people::people::TrackRating,
    },
    /// The library no longer holds the track: the person deleted it from the
    /// library, and playback has not yet moved to another track.
    Removed,
}

impl NowPlayingDisplay {
    /// The track as the library shows it when the library holds it, and
    /// `Removed` when it read none.
    pub fn of(track: Option<bae_people::people::ListedTrack>) -> Self {
        track.map_or(Self::Removed, |track| Self::Library {
            display: track.display,
            rating: track.rating,
        })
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
/// the service's values with the current display of the track the row
/// names, the queue's repeat mode, and why playback last failed.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlayingValues {
    pub playback: crate::PlaybackValues<NowPlayingTrack, NowPlayingTrack<String>>,
    pub repeat_mode: crate::RepeatMode,
    /// Why playback last failed; `None` once playback plays again or the
    /// person dismisses the failure notice.
    pub failure: Option<crate::PlaybackErrorReason>,
}
