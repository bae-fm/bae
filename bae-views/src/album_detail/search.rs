//! Resolved search-result types (`SearchResults`, `AlbumSearchResult`,
//! track hits, composer hits, and work hits) and the pure projections
//! that produce them.

use super::*;
use crate::{DbArtistSummary, DbComposerSummary, DbLibrarySearchResults, DbWorkSummary};
use bae_records::DbAlbumSummary;

#[derive(Debug, Clone, Default)]
pub struct SearchResults {
    pub albums: Vec<AlbumSearchResult>,
    pub artists: Vec<DbArtistSummary>,
    pub tracks: Vec<bae_members::profiles::ListedTrack>,
    pub composers: Vec<DbComposerSummary>,
    pub works: Vec<DbWorkSummary>,
    /// Whether the search found anything of any kind.
    pub found: bool,
    /// How many rows each section lists, which decides whether it shows.
    pub section_counts: crate::SearchSectionCounts,
}

impl SearchResults {
    /// Each hit as its row reads it, with the version of its cover or image.
    pub(crate) fn from_raw(raw: DbLibrarySearchResults) -> SearchResults {
        SearchResults {
            albums: raw.albums.into_iter().map(AlbumSearchResult::from_raw).collect(),
            tracks: raw.tracks,
            artists: raw.artists,
            composers: raw.composers,
            works: raw.works,
            found: raw.found,
            section_counts: raw.section_counts,
        }
    }
}

/// An album hit: what its row shows of the album, with its cover.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumSearchResult {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub artist_line: bae_types::credits::CreditLine,
    /// The album's cover — its primary release's — or `None` when there is no cover
    /// row. The search UI fetches the bytes by image id and caches under
    /// `(id, version)`. The primary release id itself isn't surfaced: search
    /// navigates by album id.
    pub cover: Option<ImageRef>,
}

impl AlbumSearchResult {
    pub(crate) fn from_raw(raw: DbAlbumSummary) -> AlbumSearchResult {
        let cover = cover_ref(&raw.primary_release_id, raw.cover_version);
        AlbumSearchResult {
            id: raw.id,
            title: raw.title,
            year: raw.year,
            artist_line: raw.artist_line,
            cover,
        }
    }
}
