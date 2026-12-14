//! The artist views: the listing of the artists the library shows.
//!
//! Its tables and the triggers keeping them are `artist.sql`.

use super::*;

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

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
