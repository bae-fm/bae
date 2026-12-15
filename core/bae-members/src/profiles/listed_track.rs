//! A track as every list that shows tracks hands it to the apps: the playlist
//! page, the queue, History, search, a work's recordings and a composer's
//! track credits. Each read spreads
//! [`ListedTracks`](bae_records::records::track_display::ListedTracks), and
//! [`ListedTrack`] is the record each list embeds beside its own fields.

use super::*;
use bae_records::records::track_display::ListedTrackDocument;
pub use bae_records::records::track_display::TrackRating;

/// A track as a list shows it: what every row of a track has, whichever list
/// it is in.
#[derive(Debug, Clone, PartialEq)]
pub struct ListedTrack {
    pub track_id: String,
    /// What playback shows of the track: its title, its credit line (§2.3), its
    /// album and release, and the cover of its release.
    pub display: bae_records::TrackDisplay,
    pub duration_ms: u64,
    /// The rating the row shows: this person's rating of the track under the
    /// library's rating system for tracks.
    pub rating: TrackRating,
}

impl ListedTrack {
    /// The track a read's join of
    /// [`ListedTracks`](bae_records::records::track_display::ListedTracks)
    /// gives.
    pub fn of_row(row: bae_records::records::track_display::ListedTracks) -> Self {
        Self::of(row.into_document())
    }

    /// The track a left join of
    /// [`ListedTracks`](bae_records::records::track_display::ListedTracks)
    /// gives. A track a row names is always there to read, so a missing one
    /// fails.
    pub fn of_left_joined(
        row: Option<bae_records::records::track_display::ListedTracks>,
    ) -> Result<Self, DbError> {
        let row = row.ok_or_else(|| DbError::unreadable("a listed track", None::<String>))?;
        Ok(Self::of_row(row))
    }

    /// The track `document` writes.
    pub fn of(document: ListedTrackDocument) -> Self {
        let (track_id, display, duration_ms, rating) = document.into_parts();
        Self { track_id, display, duration_ms, rating }
    }
}
