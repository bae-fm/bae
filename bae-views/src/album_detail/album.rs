//! Resolved album types.
//!
//! A release's track list ([`AlbumTrackList`]) and the album's summary.

use super::*;
use crate::DbAlbumAppearance;
use bae_records::DbAlbumSummary;

/// What the album page reads: the album, the release the person chose on
/// its page, and the track the person opened the page at.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlbumDetailRequest {
    pub album_id: String,
    /// The release the person chose on the album's page, or `None` to show
    /// the primary release.
    pub chosen_release_id: Option<String>,
    /// The track the person opened the page at, or `None` when the page
    /// opens at its top.
    pub track_id: Option<String>,
}

impl AlbumDetailRequest {
    /// The album `album_id`, showing its primary release. Only tests build a
    /// request this way: the apps send the release the person chose.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn album(album_id: String) -> Self {
        AlbumDetailRequest { album_id, chosen_release_id: None, track_id: None }
    }
}

/// One release's tracks as its page draws them.
#[derive(Debug, Clone)]
pub struct AlbumTrackList {
    /// The tracks by side, in playing order.
    pub track_groups: Vec<TrackGroup>,
}

/// The slim projection a list view renders.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumSummary {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub is_compilation: bool,
    pub artist_line: bae_types::credits::CreditLine,
    /// The album's lowest-ordered release: the one whose cover it shows and
    /// that plays by default.
    pub primary_release_id: String,
    /// The album's cover — its primary release's — or `None` when there is no cover
    /// row. Carried on the *summary* so a cover change updates its subscribed
    /// value: the version moves when the bytes do and the cover reloads.
    pub cover: Option<ImageRef>,
}

impl AlbumSummary {
    /// The album as its row reads it, its cover the one its primary release's
    /// cover version names.
    pub fn from_raw(raw: DbAlbumSummary) -> AlbumSummary {
        let primary_release_id = raw.primary_release_id;
        let cover = cover_ref(&primary_release_id, raw.cover_version);
        AlbumSummary {
            id: raw.id,
            title: raw.title,
            year: raw.year,
            is_compilation: raw.is_compilation,
            artist_line: raw.artist_line,
            primary_release_id,
            cover,
        }
    }
}

/// One album of an artist's page.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumAppearance {
    pub album: AlbumSummary,
    /// Another device alone holds audio from the album's default release.
    pub primary_release_unplayable: bool,
}

impl AlbumAppearance {
    pub fn from_raw(raw: DbAlbumAppearance) -> AlbumAppearance {
        AlbumAppearance {
            album: AlbumSummary::from_raw(raw.album),
            primary_release_unplayable: raw.primary_release_unplayable,
        }
    }
}
