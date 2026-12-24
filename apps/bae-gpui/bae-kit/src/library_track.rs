use crate::{BridgeListedTrack, BridgeNowPlayingDisplay};

/// The library's track behind what a screen shows of a track.
pub trait LibraryTrack {
    /// `None` once the library no longer holds the track.
    fn library_track(&self) -> Option<&BridgeListedTrack>;
}

impl LibraryTrack for BridgeNowPlayingDisplay {
    fn library_track(&self) -> Option<&BridgeListedTrack> {
        match self {
            Self::Library { track } => Some(track),
            Self::Removed => None,
        }
    }
}
