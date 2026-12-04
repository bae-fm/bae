//! The phones' Releases page under Storage (§4.2): every release with its
//! album's title and credits, its files' total size and where its files are
//! on this phone, sorted by album title and filtered by whether this phone
//! keeps every file whole, and the count and total size of the shown list.
//!
//! It reads `release_listing` (`storage.sql`) with no index of its own: a
//! phone's library lists in one pass, and the Mac's sorted and filtered
//! statements stay as they are.

use super::*;
use bae_records::records::query::AlbumSummaryRow;

/// Which releases the phones' list keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneReleaseFilter {
    All,
    /// The releases this phone keeps whole.
    Pinned,
    /// Every other release.
    NotPinned,
}

impl PhoneReleaseFilter {
    /// The value of `pinned` the statements keep releases by: 1 for the
    /// pinned ones, 0 for the others, `None` for every release.
    fn pinned(self) -> Option<i64> {
        match self {
            Self::All => None,
            Self::Pinned => Some(1),
            Self::NotPinned => Some(0),
        }
    }
}

/// Where a release's files are on this phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneReleasePlace {
    /// This phone keeps every file whole.
    Pinned,
    /// This phone's download queue holds it, waiting or downloading.
    Pinning,
    /// Its files are in storage and not pinned here.
    InCloud,
    /// Its files are on one other device only.
    OnAnotherDevice,
}

/// One row of the phones' list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneReleaseRow {
    pub release_id: String,
    /// The release's album title.
    pub title: String,
    /// The album's credits.
    pub artist_line: bae_types::credits::CreditLine,
    pub total_size: u64,
    pub place: PhoneReleasePlace,
    /// The album's cover, its primary release's, or `None` when it has none.
    pub cover: Option<bae_records::ImageRef>,
}

/// How many releases the phones' list shows and their files' total size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhoneReleaseCounts {
    pub releases: u64,
    pub total_size: u64,
}

// Each release of the phones' list with where its files are on this phone
// (`place`: 0 pinned, 1 pinning, 2 in the cloud, 3 on another device): every
// file pinned here comes first, then the download queue's entry, then whether
// the files are stored. A pin that failed leaves the release where its files
// are.
coven::fragment!(
    PhoneListing { place: i64 },
    r#"
    SELECT kept.release_id AS phone_release_id, kept.album_id AS phone_album_id,
           kept.total_size AS phone_total_size,
           kept.album_title_sort_key AS phone_title_key, kept.created_at AS phone_added,
           CASE WHEN kept.file_count > 0 AND kept.pinned_count = kept.file_count THEN 0
                WHEN kept.download_queued = 1 THEN 1
                WHEN kept.stored = 0 THEN 3
                ELSE 2 END AS place
    FROM release_listing AS kept
"#
);

// The releases of the list under a filter, by album title, then when they
// were added, then id; `pinned` is 1 for the pinned ones, 0 for the others
// and NULL for every release.
coven::read!(
    writer PhoneReleaseRows(pinned: Option<i64>),
    r#"
    SELECT listed.*, album.*
    FROM @crate::phone_releases::PhoneListing AS listed
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS album
            ON album.summary_album_id = listed.phone_album_id
    WHERE :pinned IS NULL OR (listed.place = 0) = :pinned
    ORDER BY listed.phone_title_key, listed.phone_added, listed.phone_release_id
"#
);

// How many releases the list under a filter shows and their files' total
// size.
coven::read!(
    writer PhoneReleaseTotals(pinned: Option<i64>) { releases: u64, total_size: u64 },
    r#"
    SELECT COUNT(*) AS releases, COALESCE(SUM(listed.phone_total_size), 0) AS total_size
    FROM @crate::phone_releases::PhoneListing AS listed
    WHERE :pinned IS NULL OR (listed.place = 0) = :pinned
"#
);

fn place_of(place: i64) -> Result<PhoneReleasePlace, DbError> {
    match place {
        0 => Ok(PhoneReleasePlace::Pinned),
        1 => Ok(PhoneReleasePlace::Pinning),
        2 => Ok(PhoneReleasePlace::InCloud),
        3 => Ok(PhoneReleasePlace::OnAnotherDevice),
        place => Err(DbError::unreadable("a release's place on this phone", place)),
    }
}

impl LibraryViews {
    /// Follow the releases of the phones' list under `filter`: each with its
    /// album's title and credits, its files' size and where they are on this
    /// phone, by album title.
    pub fn subscribe_phone_releases(
        &self,
        filter: PhoneReleaseFilter,
    ) -> coven::LiveQuery<Vec<PhoneReleaseRow>, bae_store::DbError> {
        self.store.subscribe(PhoneReleaseRowsParams { pinned: filter.pinned() }).process(|rows| {
            rows.into_iter()
                .map(|row| {
                    let album: AlbumSummaryRow = row.album.into_row()?;
                    let album = album.process()?;
                    let cover =
                        bae_records::cover_ref(&album.primary_release_id, album.cover_version);
                    Ok(PhoneReleaseRow {
                        release_id: row.listed.phone_release_id,
                        title: album.title,
                        artist_line: album.artist_line,
                        total_size: u64::try_from(row.listed.phone_total_size).map_err(
                            |_negative| {
                                DbError::unreadable("a release's size", row.listed.phone_total_size)
                            },
                        )?,
                        place: place_of(row.listed.place)?,
                        cover,
                    })
                })
                .collect()
        })
    }

    /// Follow how many releases the phones' list under `filter` shows and
    /// their files' total size. The count is a query of its own, apart from
    /// the rows, because every release added or removed changes it.
    pub fn subscribe_phone_release_counts(
        &self,
        filter: PhoneReleaseFilter,
    ) -> coven::LiveQuery<PhoneReleaseCounts, bae_store::DbError> {
        self.store.subscribe_row(PhoneReleaseTotalsParams { pinned: filter.pinned() }).process(
            |row| Ok(PhoneReleaseCounts { releases: row.releases, total_size: row.total_size }),
        )
    }
}

#[cfg(test)]
#[path = "phone_releases_tests.rs"]
mod tests;
