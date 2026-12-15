//! A release as the library's records state it: the fragment states every
//! public fact of the rows it reads, derived facts included, for a read that
//! selects the columns it needs. Each aggregate is a subquery of its own row,
//! so a read that leaves a column out skips its work. A release's catalog
//! records are [`ReleaseRecords`](super::fragments::ReleaseRecords), its cover
//! [`CoverVersion`](super::files::CoverVersion), its storage and upload
//! progress [`ReleaseStorage`](crate::release_storage::ReleaseStorage) and its
//! tracks [`Track`](super::track_fragments::Track).

// Each release with its album: the release's own columns, its labels,
// barcodes, media and Discogs details, the year it shows (its pressing's,
// else its album's), its number among its album's releases (counted from 1
// by album order, then id), how many tracks it has and how long they play,
// its cover's version (NULL for a release with no cover), and its album's
// title, year, credits, whether the album is a compilation and when it was
// made.
coven::fragment!(
    Release complete {
        album_order: f64,
        shown_year: Option<i64>,
        release_number: Option<i64>,
        track_count: i64,
        cover_version: Option<String>,
        album_year: Option<i64>,
        is_compilation: bool,
    },
    r#"
    SELECT release.id AS release_id, release.album_id, release.album_order,
           release.release_name, release.year, COALESCE(release.year, album.year) AS shown_year,
           release.country, release.region, release.status, release.packaging,
           release.source_folder_name, release.album_loudness_lufs, release.album_peak_linear,
           release.created_at,
           @crate::records::pressing_columns::ReleaseLabels(parent: release) AS labels,
           @crate::records::pressing_columns::ReleaseBarcodes(parent: release) AS barcodes,
           @crate::records::pressing_columns::ReleaseMedia(parent: release) AS media,
           @crate::records::pressing_columns::ReleaseDiscogsDetails(parent: release)
               AS discogs_details,
           (SELECT numbered.number FROM release_number_in_album AS numbered
            WHERE numbered.release_id = release.id) AS release_number,
           (SELECT COUNT(*) FROM tracks AS counted
            WHERE counted.release_id = release.id) AS track_count,
           @crate::records::track_group_fragments::TotalDuration(parent: release)
               AS total_duration,
           (SELECT cover.version FROM @crate::records::files::CoverVersion AS cover
            WHERE cover.id = release.id) AS cover_version,
           album.title AS album_title, album.year AS album_year, album.is_compilation,
           album.created_at AS album_created_at,
           @crate::records::fragments::AlbumCredits(parent: album) AS album_credits
    FROM releases AS release
    JOIN albums AS album ON album.id = release.album_id
"#
);

// The release `release` as [`Release`] states it.
#[cfg(test)]
coven::read!(
    ReleaseAsStated(release: String),
    r#"
    SELECT held.*
    FROM @crate::records::release_fragments::Release AS held
    WHERE held.release_id = :release
"#
);

#[cfg(test)]
#[path = "release_fragments_tests.rs"]
mod tests;
