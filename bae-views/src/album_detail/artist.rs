//! Resolved artist types and their pure projections from DB aggregates.

use super::*;
use crate::DbArtistSummary;

/// One existing library artist offered by an artist picker. Unlike the artist
/// browser, this includes rows without album links and keeps every exact ID a
/// person can use to distinguish otherwise identical names.
#[derive(Debug, Clone, PartialEq)]
pub struct ArtistSearchResult {
    pub artist: bae_records::DbArtist,
    pub image: Option<ImageRef>,
    /// The artist's other printed name that the search text matched, which
    /// explains why the picker found the artist.
    pub matched_credit_name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArtistDetail {
    pub artist: DbArtistSummary,
    /// The artist's other printed names, which its page lists and edits.
    pub credit_names: Vec<bae_records::credits::ArtistCreditName>,
    pub albums: Vec<AlbumAppearance>,
    /// How many other printed names the page lists, which decides whether
    /// it shows them.
    pub credit_name_count: u64,
}
