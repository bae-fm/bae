//! A track as playback shows it: the now-playing surfaces, the queue's rows
//! and the system media controls. [`DisplayedTrack`] is the fragment every
//! read of that display spreads.

use super::*;

/// A track as the now-playing bar, the queue, and the system media controls
/// show it, read from the library's current state.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackDisplay {
    pub title: String,
    /// The artists the track credits, or its album's when it credits none;
    /// `None` when neither credits an artist.
    pub artist_line: Option<bae_types::credits::CreditLine>,
    pub album_id: String,
    /// The release the track is on, which may be any of its album's releases.
    pub release_id: String,
    pub album_title: String,
    /// The track's own release's cover, versioned, so new bytes replace the
    /// copy a UI decoded; `None` when that release has no cover.
    pub cover_image: Option<crate::ImageRef>,
}

impl TrackDisplay {
    /// The display of a track with `title` and the credits `artist_line`
    /// prints, on the release `release_id`, which `release` describes.
    fn of(
        title: String,
        artist_line: bae_types::credits::CreditLine,
        release_id: String,
        release: ShownReleaseDocument,
    ) -> Self {
        Self {
            title,
            artist_line: (!artist_line.is_empty()).then_some(artist_line),
            // A release's cover image is keyed by the release's id.
            cover_image: crate::cover_ref(&release_id, release.cover_version),
            album_id: release.album_id,
            release_id,
            album_title: release.album_title,
        }
    }
}

// The release a track is on as the track's display names it, as one JSON
// object: its album, and the version of its own cover, not the album's primary
// release's.
coven::fragment!(
    ShownRelease on tracks {
        struct ShownReleaseDocument {
            album_id: String,
            album_title: String,
            cover_version: Option<String>
        }
        shown_release: json<ShownReleaseDocument>
    },
    r#"
    SELECT json_object(
               'album_id', album.id,
               'album_title', album.title,
               'cover_version', (SELECT cover.version
                                 FROM @crate::records::files::CoverVersion AS cover
                                 WHERE cover.id = release.id)) AS shown_release
    FROM releases AS release
    JOIN albums AS album ON album.id = release.album_id
    WHERE release.id = @parent.release_id
"#
);

/// A track's rating as its row shows it, as SQL writes it into the row's
/// document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TrackRating {
    /// *None*: the row shows no rating.
    Hidden,
    /// *Stars*: the stars this person gave the track.
    Stars(Option<bae_types::stars::Stars>),
    /// *Heart*: whether this person hearted the track.
    Heart(bool),
}

/// A track as a list shows it, as [`ListedTracks`] writes it: what every
/// list that shows tracks hands the apps, whichever list it is.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct ListedTrackDocument {
    pub track_id: String,
    /// The release the track is on, which may be any of its album's releases.
    pub release_id: String,
    pub title: String,
    /// The credits the track shows: its own, else its album's.
    pub artist_line: super::read::CreditListLine,
    /// The track's album and the version of its own release's cover.
    pub release: ShownReleaseDocument,
    pub duration_ms: u64,
    /// The rating the row shows, which the library's rating system for
    /// tracks decides.
    pub rating: TrackRating,
}

// Each track as a list shows it, as one JSON object ([`ListedTrackDocument`])
// beside its id as `listed_track_id`: its ids, title, shown credits, release
// ([`ShownRelease`]), length and the rating `given` gives it, as the JSON of a
// [`TrackRating`]. Every read of a
// list of tracks joins it, so each list hands the apps the same fields. Like
// [`DisplayedTrack`], it reads `tracks` alone, so that SQLite flattens it where
// a read puts it on the right of a LEFT JOIN.
coven::fragment!(
    ListedTracks complete with given(track_id TEXT, shown TEXT) {
        listed: json<ListedTrackDocument>
    },
    r#"
    SELECT track.id AS listed_track_id,
           json_object(
               'track_id', track.id, 'release_id', track.release_id, 'title', track.title,
               'artist_line', json(@crate::records::credit_fragments::TrackCredits(parent: track)),
               'release', json(@crate::records::track_display::ShownRelease(parent: track)),
               'duration_ms', track.duration_ms,
               'rating', json((SELECT seen.shown FROM given AS seen
                               WHERE seen.track_id = track.id)))
               AS listed
    FROM tracks AS track
"#
);

// Each track as playback shows it: its id as `display_track_id`, its title, its release and place in that release's playing order, the credits it shows and the release as it shows it.
// The fragment reads `tracks` alone, so that SQLite flattens it where a read
// puts it on the right of a LEFT JOIN: a subquery that is itself a join would
// be built there for every track in the library.
coven::fragment!(
    DisplayedTrack complete,
    r#"
    SELECT track.id AS display_track_id, track.title, track.release_id,
           track.position AS playing_position,
           @crate::records::credit_fragments::TrackCredits(parent: track) AS credits,
           @crate::records::track_display::ShownRelease(parent: track) AS release
    FROM tracks AS track
"#
);

impl ListedTrackDocument {
    /// The track's id, what playback displays of it, its length and the
    /// rating its row shows.
    pub fn into_parts(self) -> (String, TrackDisplay, u64, TrackRating) {
        let display = TrackDisplay::of(
            self.title,
            self.artist_line.into_line(),
            self.release_id,
            self.release,
        );
        (self.track_id, display, self.duration_ms, self.rating)
    }
}

impl ListedTracks {
    /// The track's document.
    pub fn into_document(self) -> ListedTrackDocument {
        self.listed
    }
}

impl DisplayedTrack {
    /// The track's display. A track's release and its credits are always
    /// there to read, so a missing one fails.
    pub fn into_display(self) -> Result<TrackDisplay, DbError> {
        let missing = |what: &str| {
            DbError::unreadable(
                format!("the {what} of track {}", self.display_track_id),
                None::<String>,
            )
        };
        let shown = self.release.ok_or_else(|| missing("release"))?.shown_release;
        let credits = self.credits.ok_or_else(|| missing("credits"))?;
        Ok(TrackDisplay::of(
            self.title,
            super::read::credit_line_of_json(&credits.credits)?,
            self.release_id,
            shown,
        ))
    }
}
