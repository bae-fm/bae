//! The artist and composer rows that library search and browse show.

use bae_store::{query::to_u64, DbError};

use crate::BridgeCountLabel;

// Each artist the artist list shows, with its count of the albums whose
// credits show it, and its image's version.
coven::fragment!(
    ArtistRow { listed_id: sql, version: Option<String> }
    record BridgeArtistSummary {
        person_id,
        name,
        count_line: crate::BridgeCountLabel =
            crate::reads::person_rows::album_count_line(album_count)?,
        image: Option<crate::BridgeImageRef> =
            crate::reads::person_image(person_id, version),
    },
    r#"
    SELECT listing.person_id AS listed_id, listing.album_count, artist.person_id, artist.name,
           image.version
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

/// The line under an artist's name: how many albums credit the artist.
fn album_count_line(album_count: i64) -> Result<BridgeCountLabel, DbError> {
    Ok(bae_views::album_count_line(to_u64(album_count, "a count")?))
}

// Each artist the composer list shows, with how many works it is credited on,
// and its image's version.
coven::fragment!(
    ComposerRow { listed_id: sql, version: Option<String> }
    record BridgeComposerSummary {
        person_id,
        name,
        count_line: crate::BridgeCountLabel =
            crate::reads::person_rows::work_count_line(work_count)?,
        image: Option<crate::BridgeImageRef> =
            crate::reads::person_image(person_id, version),
    },
    r#"
    SELECT listing.person_id AS listed_id, listing.work_count, artist.person_id, artist.name,
           image.version
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

/// The line under a composer's name: how many works it is credited on.
fn work_count_line(work_count: i64) -> Result<BridgeCountLabel, DbError> {
    Ok(bae_views::work_count_line(to_u64(work_count, "a count")?))
}
