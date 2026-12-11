//! The artist views: the artists library search finds, as the artist list
//! shows them.
//!
//! Its tables and the triggers keeping them are `artist.sql`.

use super::*;
use bae_records::records::files::PersonImageVersion;

impl LibraryViews {
    /// How many artists the library views list.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn listed_artist_count(&self) -> Result<u64, DbError> {
        list_count(self.store.read_row(ArtistListingLengthParams {}).await?.entries)
    }
}

// How many artists the library views list.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ArtistListingLength { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @crate::fragments::ArtistListing AS listing
"#
);

// Each artist the artist list shows (`artist_listing`), with its count of the
// albums whose credit lists (`album_people`) show it, and its image's
// version. A track's credits (`track_people`) list no artist. Various Artists
// is an `people` row like any other and lists like one.
coven::fragment!(
    ListedArtist { listed_id: sql },
    r#"
    SELECT listing.person_id AS listed_id, listing.album_count, artist.*, image.*
    FROM artist_listing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

impl ListedArtist {
    /// The artist as its row shows it.
    pub(crate) fn into_summary(self) -> Result<DbArtistSummary, DbError> {
        Ok(DbArtistSummary::of(
            self.artist.into_person()?,
            self.image.and_then(PersonImageVersion::into_version),
            self.album_count,
        ))
    }
}

// The first `limit` artists library search finds for `pattern`, in name
// order, ties going by id, each with its place in that order, from 1, how many
// artists these are, and the artist as the artist list shows it.
coven::fragment!(
    FoundArtists(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT listing.person_id, listing.name_sort_key
          FROM artist_listing AS listing
          WHERE listing.person_id IN (
              SELECT matched.person_id
              FROM @crate::album_search::ArtistsFound(pattern: :pattern) AS matched)
          ORDER BY listing.name_sort_key, listing.person_id
          LIMIT :limit) AS picked
    CROSS JOIN @crate::artist::ListedArtist AS shown ON shown.listed_id = picked.person_id
"#
);

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
