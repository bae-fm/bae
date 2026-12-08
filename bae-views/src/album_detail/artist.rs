//! Resolved artist types and their pure projections from DB aggregates.

use super::*;

/// One existing library artist offered by an artist picker. Unlike the artist
/// browser, this includes rows without album links and keeps every exact ID a
/// person can use to distinguish otherwise identical names.
#[derive(Debug, Clone, PartialEq)]
pub struct ArtistSearchResult {
    pub artist: bae_records::DbPerson,
    pub image: Option<ImageRef>,
    /// The artist's other printed name that the search text matched, which
    /// explains why the picker found the artist.
    pub matched_credit_name: Option<String>,
    /// What MusicBrainz says of the artist, which the picker shows under the
    /// name when the search matched no other name; none when it says nothing.
    pub says: Option<bae_catalogs::musicbrainz::MbArtistSays>,
}
