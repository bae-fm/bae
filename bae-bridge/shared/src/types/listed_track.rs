use super::{
    BridgeCreditLine, BridgeDurationClock, BridgeImageRef, BridgeListedTrack, BridgeStars,
};

/// A track as the now-playing bar, the queue, and the system media controls
/// show it, read from the library's current state.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackDisplay {
    pub title: String,
    /// `None` when neither the track nor its album credits an artist.
    pub artist_line: Option<BridgeCreditLine>,
    pub album_id: String,
    /// The release the track is on, which may be any of its album's releases.
    pub release_id: String,
    pub album_title: String,
    /// The track's own release's cover, versioned so the UI's art cache key
    /// changes with the cover bytes; `None` when that release has no cover.
    pub cover_image: Option<BridgeImageRef>,
}

impl BridgeTrackDisplay {
    pub fn from_core(display: bae_playback::TrackDisplay) -> Self {
        let bae_playback::TrackDisplay {
            title,
            artist_line,
            album_id,
            release_id,
            album_title,
            cover_image,
        } = display;
        Self {
            title,
            artist_line: (!artist_line.is_empty()).then_some(artist_line),
            album_id,
            release_id,
            album_title,
            cover_image,
        }
    }
}

/// What playback does with the track a list's row shows, while the row's
/// track is the one playback names. Mirrors
/// `bae_playback::tables::now::CurrentTrackState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCurrentTrackState {
    /// Playback prepares the track or waits on its audio.
    Loading,
    Playing,
    Paused,
}

mirror_enum! {
    BridgeCurrentTrackState = bae_playback::tables::now::CurrentTrackState,
    from_core: pub fn,
    variants: {
        Loading,
        Playing,
        Paused,
    },
}

/// A track's rating as its row shows it under the library's rating system
/// for tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackRating {
    /// *None*: the row shows no rating.
    Hidden,
    /// *Stars*: the stars this person gave the track.
    Stars { mine: Option<BridgeStars> },
    /// *Heart*: whether this person hearted the track.
    Heart { hearted: bool },
}

impl BridgeTrackRating {
    pub fn from_core(rating: bae_views::album_detail::TrackRating) -> Self {
        use bae_views::album_detail::TrackRating;
        match rating {
            TrackRating::Hidden => Self::Hidden,
            TrackRating::Stars(mine) => Self::Stars { mine: mine.map(BridgeStars::from_core) },
            TrackRating::Heart(hearted) => Self::Heart { hearted },
        }
    }
}

impl BridgeListedTrack {
    pub fn from_core(track: bae_members::profiles::ListedTrack) -> Self {
        let bae_members::profiles::ListedTrack { track_id, display, duration_ms, rating } = track;
        Self {
            track_id,
            display: BridgeTrackDisplay::from_core(display),
            duration_clock: BridgeDurationClock::of_length(duration_ms),
            duration_ms,
            rating: BridgeTrackRating::from_core(rating),
        }
    }
}
