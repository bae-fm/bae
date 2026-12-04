//! The phones' Releases page under Storage (§4.2): every release with its
//! album's title and credits, its files' total size and where its files are
//! on this phone, sorted by album title and filtered by whether this phone
//! keeps every file whole, and the count and total size of the shown list.
//!
//! It reads `release_listing` (`storage.sql`) with statements of its own and no
//! index of its own: a phone's library lists in one pass.

use super::*;
use bae_records::records::query::AlbumSummaryRow;
use bae_store::list_windows::{sql_bound, OrderKey, SortValue};
use bae_store::{ListWindow, WindowRead};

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

// The list's order: album title, then when the release was added, then id. The
// title is named twice, as the Storage Manager's title order names it, so that
// SQLite reads the order from the title's index. A window read returns its
// rows' keys ahead of any `*`, which coven needs to narrow a full window to the
// writes at or before its last row. `pinned` is 1 for the pinned releases, 0
// for the others and NULL for every release.

// The window of the list from the key `key_0` to `key_3` on, at most `limit`
// rows.
coven::read!(
    writer PhoneReleaseWindow(
        pinned: Option<i64>,
        limit: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT listed.phone_title_key AS key_0, listed.phone_title_key AS key_1,
           listed.phone_added AS key_2, listed.phone_release_id AS key_3,
           listed.*, album.*
    FROM @crate::phone_releases::PhoneListing AS listed
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS album
            ON album.summary_album_id = listed.phone_album_id
    WHERE (:pinned IS NULL OR (listed.place = 0) = :pinned)
      AND (listed.phone_title_key, listed.phone_title_key,
           listed.phone_added, listed.phone_release_id)
          >= (:key_0, :key_1, :key_2, :key_3)
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT :limit
"#
);

// [`PhoneReleaseWindow`] from the list's top.
coven::read!(
    writer PhoneReleaseTop(pinned: Option<i64>, limit: i64) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT listed.phone_title_key AS key_0, listed.phone_title_key AS key_1,
           listed.phone_added AS key_2, listed.phone_release_id AS key_3,
           listed.*, album.*
    FROM @crate::phone_releases::PhoneListing AS listed
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS album
            ON album.summary_album_id = listed.phone_album_id
    WHERE (:pinned IS NULL OR (listed.place = 0) = :pinned)
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT :limit
"#
);

// How many releases of the list come before the key.
coven::read!(
    writer PhoneReleasesBefore(
        pinned: Option<i64>,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT COUNT(*) AS rows_before
    FROM @crate::phone_releases::PhoneListing AS listed
    WHERE (:pinned IS NULL OR (listed.place = 0) = :pinned)
      AND (listed.phone_title_key, listed.phone_title_key,
           listed.phone_added, listed.phone_release_id)
          < (:key_0, :key_1, :key_2, :key_3)
"#
);

// The key of the release at `position`, or of the last one when the list ends
// before it. SQLite reads the offset -1 of an empty list as 0, where there is
// no row.
coven::read!(
    writer PhoneReleaseKeyAt(pinned: Option<i64>, position: i64) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT listed.phone_title_key AS key_0, listed.phone_title_key AS key_1,
           listed.phone_added AS key_2, listed.phone_release_id AS key_3
    FROM @crate::phone_releases::PhoneListing AS listed
    WHERE (:pinned IS NULL OR (listed.place = 0) = :pinned)
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*)
         FROM @crate::phone_releases::PhoneListing AS counted
         WHERE (:pinned IS NULL OR (counted.place = 0) = :pinned)) - 1)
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

/// A row of the list's window as its read returns it: its key and its two
/// halves.
type ListedRow = (OrderKey, PhoneListing, bae_records::records::fragments::AlbumSummary);

/// The read of the list's rows in `window` under `filter`, each with its key:
/// from the order's first row for a window from the top, else from the key.
fn phone_window_read(
    filter: PhoneReleaseFilter,
    window: &ListWindow,
) -> Result<coven::ReadAs<ListedRow>, DbError> {
    let (pinned, limit) = (filter.pinned(), sql_bound(window.limit));
    macro_rules! keyed {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                (
                    OrderKey::new(vec![row.key_0, row.key_1, row.key_2, row.key_3]),
                    row.listed,
                    row.album,
                )
            })
        };
    }
    Ok(match &window.from {
        None => keyed!(PhoneReleaseTopParams { pinned, limit }),
        Some(from) => {
            let [key_0, key_1, key_2, key_3] = key_values(from)?;
            keyed!(PhoneReleaseWindowParams { pinned, limit, key_0, key_1, key_2, key_3 })
        }
    })
}

fn key_values(key: &OrderKey) -> Result<[SortValue; 4], DbError> {
    key.values_array()
        .ok_or_else(|| DbError::unreadable("a phone release list key", key.values().len()))
}

/// The window `window` of the list from the rows its read returned.
fn phone_window_of(
    window: &ListWindow,
    rows: Vec<ListedRow>,
) -> Result<WindowRead<PhoneReleaseRow>, DbError> {
    let rows = rows
        .into_iter()
        .map(|(key, listed, album)| Ok((phone_row_of(listed, album)?, key)))
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok(WindowRead { window: window.clone(), rows })
}

fn phone_row_of(
    listed: PhoneListing,
    album: bae_records::records::fragments::AlbumSummary,
) -> Result<PhoneReleaseRow, DbError> {
    let album: AlbumSummaryRow = album.into_row()?;
    let album = album.process()?;
    let cover = bae_records::cover_ref(&album.primary_release_id, album.cover_version);
    Ok(PhoneReleaseRow {
        release_id: listed.phone_release_id,
        title: album.title,
        artist_line: album.artist_line,
        total_size: u64::try_from(listed.phone_total_size).map_err(|_negative| {
            DbError::unreadable("a release's size", listed.phone_total_size)
        })?,
        place: place_of(listed.place)?,
        cover,
    })
}

/// One delivery of the phones' list's window as the list shows it.
pub fn resolve_phone_release_window(read: WindowRead<PhoneReleaseRow>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, crate::ListRows::PhoneReleases)
}

/// The phones' list's count as the list shows it: its releases and their
/// files' total size.
pub fn resolve_phone_release_count(counts: PhoneReleaseCounts) -> crate::ListCount {
    crate::ListCount {
        rows: counts.releases,
        items: counts.releases,
        extra: crate::ListCountExtra::Storage { total_size: counts.total_size, searching: false },
    }
}

impl LibraryViews {
    /// Follow one window of the phones' list under `filter`: the releases from
    /// a key of its order on, each with its album's title and credits, its
    /// files' size and where they are on this phone.
    pub fn subscribe_phone_release_window(
        &self,
        filter: PhoneReleaseFilter,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<PhoneReleaseRow>, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, move |window| phone_window_read(filter, window))
            .process(|window, rows| phone_window_of(window, rows))
    }

    /// Follow how many releases of the phones' list under `filter` come before
    /// the row at a key. The caller sets a new key on the same live query.
    pub fn subscribe_phone_release_position(
        &self,
        filter: PhoneReleaseFilter,
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        self.store
            .subscribe_reconfigurable(initial, move |key| {
                let [key_0, key_1, key_2, key_3] = key_values(key)?;
                let statement = PhoneReleasesBeforeParams {
                    pinned: filter.pinned(),
                    key_0,
                    key_1,
                    key_2,
                    key_3,
                };
                Ok(coven::ReadAs::new(statement, |row| row.rows_before))
            })
            .process(|_, before| bae_store::exactly_one::<coven::ReadAs<u64>, _>(before))
    }

    /// The key of the release at `position` of the phones' list under
    /// `filter`, or of its last row when it ends before it; `None` for an
    /// empty list.
    pub async fn phone_release_key_at(
        &self,
        filter: PhoneReleaseFilter,
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let statement =
            PhoneReleaseKeyAtParams { pinned: filter.pinned(), position: sql_bound(position) };
        self.store
            .read(move |sql| {
                Ok(bae_store::statement_optional(&sql, &statement)?
                    .map(|row| OrderKey::new(vec![row.key_0, row.key_1, row.key_2, row.key_3])))
            })
            .await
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
