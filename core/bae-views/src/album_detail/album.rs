//! Resolved album types.
//!
//! The album's summary, and one album of an artist's page.

use super::*;
use bae_records::DbAlbumSummary;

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
