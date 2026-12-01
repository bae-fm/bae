//! A track as every list that shows tracks hands it to the apps: the playlist
//! page, the queue, History, search, a work's recordings and a composer's
//! track credits. Each read spreads
//! [`ListedTracks`](bae_records::records::track_display::ListedTracks), and
//! [`ListedTrack`] is the record each list embeds beside its own fields.

use super::*;
use bae_records::records::track_display::ListedTrackDocument;
use bae_types::stars::Stars;

/// A track's rating as its row shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackRating {
    /// *None*: the row shows no rating.
    Hidden,
    /// *Stars*: the stars this person gave the track.
    Stars(Option<Stars>),
    /// *Heart*: whether this person hearted the track.
    Heart(bool),
}

impl TrackRating {
    /// How `system` shows the `stars` this person gave a track.
    pub fn of(system: RatingSystem, stars: Option<Stars>) -> Self {
        match system {
            RatingSystem::Hidden => Self::Hidden,
            RatingSystem::Stars => Self::Stars(stars),
            RatingSystem::Heart => Self::Heart(stars.is_some_and(is_heart)),
        }
    }
}

/// A track as a list shows it: what every row of a track has, whichever list
/// it is in.
#[derive(Debug, Clone, PartialEq)]
pub struct ListedTrack {
    pub track_id: String,
    /// The release the track is on, which may be any of its album's releases:
    /// what playing the track from the list starts.
    pub release_id: String,
    pub album_id: String,
    pub title: String,
    /// The track's credit line: its own credits, else its album's (§2.3).
    pub artist_line: bae_types::credits::CreditLine,
    pub album_title: String,
    /// The cover of the release the track is on.
    pub cover: Option<bae_records::ImageRef>,
    pub duration_ms: u64,
    /// This person's rating of the track under the library's rating system
    /// for tracks.
    pub rating: TrackRating,
}

impl ListedTrack {
    /// The track a read's join of
    /// [`ListedTracks`](bae_records::records::track_display::ListedTracks)
    /// gives, its rating shown under `system`.
    pub fn of_row(
        row: bae_records::records::track_display::ListedTracks,
        system: RatingSystem,
    ) -> Result<Self, DbError> {
        Self::of(row.into_document(), system)
    }

    /// The track a left join of
    /// [`ListedTracks`](bae_records::records::track_display::ListedTracks)
    /// gives, its rating shown under `system`. A track a row names is always
    /// there to read, so a missing one fails.
    pub fn of_left_joined(
        row: Option<bae_records::records::track_display::ListedTracks>,
        system: RatingSystem,
    ) -> Result<Self, DbError> {
        let row = row.ok_or_else(|| DbError::unreadable("a listed track", None::<String>))?;
        Self::of_row(row, system)
    }

    /// The track `document` writes, its rating shown under `system`, the
    /// library's rating system for tracks.
    pub fn of(document: ListedTrackDocument, system: RatingSystem) -> Result<Self, DbError> {
        let ListedTrackDocument {
            track_id,
            release_id,
            album_id,
            title,
            artist_line,
            album_title,
            cover_version,
            duration_ms,
            my_stars,
        } = document;
        let stars = my_stars
            .map(|stored| {
                Stars::from_stored(stored).ok_or_else(|| {
                    DbError::unreadable(format!("the rating of track {track_id}"), stored)
                })
            })
            .transpose()?;
        Ok(Self {
            cover: bae_records::cover_ref(&release_id, cover_version),
            track_id,
            release_id,
            album_id,
            title,
            artist_line: artist_line.into_line(),
            album_title,
            duration_ms,
            rating: TrackRating::of(system, stars),
        })
    }
}
