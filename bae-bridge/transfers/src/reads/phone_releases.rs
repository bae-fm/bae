//! The phones' Releases page under Storage (§4.2): every release with its
//! album's title and credits, its files' total size and where its files are
//! on this phone, sorted by album title and filtered by whether this phone
//! keeps every file whole, and the count and total size of the shown list.
//!
//! Its windows read the index of the album titles, or the one of the titles
//! that has the pinned releases apart from the others under a filter: a
//! statement can start at a row of an index when it names the index's first
//! column, so a filtered window is a read of its own.

use crate::screens::{BridgePhoneReleaseFilter, BridgePhoneReleasePlace};
use bae_bridge_shared::{BridgeCreditLine, BridgeImageRef, BridgeOtherDevice};
use bae_records::records::fragments::AlbumSummary;
use bae_records::release_storage::elsewhere_of_json;
use bae_store::list_windows::{
    sql_bound, window_with_start, ListWindow, OrderKey, RowsWithStart, SortValue, WindowRead,
    WindowWithStart,
};
use bae_store::{DbError, Store};

impl BridgePhoneReleaseFilter {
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

// Each release of the phones' list with whether this phone keeps every file of
// it (`phone_pinned`), and whether its pin waits or runs in the download queue
// (`phone_pinning`), which a pin that failed does not.
coven::fragment!(
    PhoneListing {
        phone_release_id: sql,
        phone_total_size: sql,
        phone_added: sql,
        phone_album_id: sql,
        phone_title_key: sql,
        phone_pinned: sql,
        phone_pinning: sql,
    },
    r#"
    SELECT kept.release_id AS phone_release_id, kept.album_id AS phone_album_id,
           kept.total_size AS phone_total_size,
           kept.album_title_sort_key AS phone_title_key, kept.created_at AS phone_added,
           kept.pinned_whole AS phone_pinned, kept.download_queued AS phone_pinning
    FROM @bae_views::fragments::ReleaseListing AS kept
"#
);

// Each release of the phones' list as its row shows it.
coven::fragment!(
    PhoneListRow {
        release_id: String,
        total_size: i64,
        pinned: bool,
        pinning: bool,
        elsewhere: String,
    }
    record BridgePhoneReleaseRow {
        release_id,
        title: String = crate::reads::phone_releases::title(album)?,
        artist_line: bae_bridge_shared::BridgeCreditLine =
            crate::reads::phone_releases::artist_line(album)?,
        total_size: u64 = checked total_size,
        place: crate::screens::BridgePhoneReleasePlace =
            crate::reads::phone_releases::place(pinned, pinning, elsewhere)?,
        cover: Option<bae_bridge_shared::BridgeImageRef> = crate::reads::phone_releases::cover(album)?,
    },
    r#"
    SELECT listed.phone_release_id AS release_id, listed.phone_total_size AS total_size,
           listed.phone_pinned AS pinned, listed.phone_pinning AS pinning,
           storage.elsewhere, album.*
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS album
            ON album.summary_album_id = listed.phone_album_id
    CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
            ON storage.release_id = listed.phone_release_id
"#
);

// The list's order: album title, then when the release was added, then id. The
// title is named twice, as the Storage Manager's title order names it, so that
// SQLite reads the order from the title's index. A window read returns its
// rows' keys ahead of any `*`, which coven needs to narrow a full window to the
// writes at or before its last row. `pinned` is 1 for the pinned releases, 0
// for the others and NULL for every release.

// The window of the list of every release from the key `key_0` to `key_3` on,
// at most `limit` rows.
coven::read!(
    PhoneReleaseWindow(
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
           shown.*
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    CROSS JOIN @crate::reads::phone_releases::PhoneListRow AS shown
            ON shown.release_id = listed.phone_release_id
    WHERE (listed.phone_title_key, listed.phone_title_key,
           listed.phone_added, listed.phone_release_id)
          >= (:key_0, :key_1, :key_2, :key_3)
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT :limit
"#
);

// [`PhoneReleaseWindow`] from the list's top.
coven::read!(
    PhoneReleaseTop(limit: i64) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT listed.phone_title_key AS key_0, listed.phone_title_key AS key_1,
           listed.phone_added AS key_2, listed.phone_release_id AS key_3,
           shown.*
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    CROSS JOIN @crate::reads::phone_releases::PhoneListRow AS shown
            ON shown.release_id = listed.phone_release_id
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT :limit
"#
);

// The same under a filter: the releases with the value `pinned`.
coven::read!(
    PhoneKeptWindow(
        pinned: i64,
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
           shown.*
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    CROSS JOIN @crate::reads::phone_releases::PhoneListRow AS shown
            ON shown.release_id = listed.phone_release_id
    WHERE listed.phone_pinned = :pinned
      AND (listed.phone_title_key, listed.phone_title_key,
           listed.phone_added, listed.phone_release_id)
          >= (:key_0, :key_1, :key_2, :key_3)
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT :limit
"#
);

// [`PhoneKeptWindow`] from the list's top.
coven::read!(
    PhoneKeptTop(pinned: i64, limit: i64) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT listed.phone_title_key AS key_0, listed.phone_title_key AS key_1,
           listed.phone_added AS key_2, listed.phone_release_id AS key_3,
           shown.*
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    CROSS JOIN @crate::reads::phone_releases::PhoneListRow AS shown
            ON shown.release_id = listed.phone_release_id
    WHERE listed.phone_pinned = :pinned
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT :limit
"#
);

// How many releases of the list come before the key.
coven::read!(
    PhoneReleasesBefore(
        pinned: Option<i64>,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @crate::reads::phone_releases::PhoneListing AS listed
            WHERE (:pinned IS NULL OR listed.phone_pinned = :pinned)
              AND listed.phone_title_key < :key_0)
         + (SELECT COUNT(*) FROM @crate::reads::phone_releases::PhoneListing AS listed
            WHERE (:pinned IS NULL OR listed.phone_pinned = :pinned)
              AND listed.phone_title_key = :key_0
              AND (listed.phone_title_key, listed.phone_added, listed.phone_release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The key of the release at `position`, or of the last one when the list ends
// before it. SQLite reads the offset -1 of an empty list as 0, where there is
// no row.
coven::read!(
    PhoneReleaseKeyAt(pinned: Option<i64>, position: i64) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT listed.phone_title_key AS key_0, listed.phone_title_key AS key_1,
           listed.phone_added AS key_2, listed.phone_release_id AS key_3
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    WHERE (:pinned IS NULL OR listed.phone_pinned = :pinned)
    ORDER BY listed.phone_title_key, listed.phone_title_key,
             listed.phone_added, listed.phone_release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*)
         FROM @crate::reads::phone_releases::PhoneListing AS counted
         WHERE (:pinned IS NULL OR counted.phone_pinned = :pinned)) - 1)
"#
);

// How many releases the list under a filter shows and their files' total
// size.
coven::read!(
    PhoneReleaseTotals(pinned: Option<i64>) { releases: u64, total_size: u64 },
    r#"
    SELECT COUNT(*) AS releases, COALESCE(SUM(listed.phone_total_size), 0) AS total_size
    FROM @crate::reads::phone_releases::PhoneListing AS listed
    WHERE :pinned IS NULL OR listed.phone_pinned = :pinned
"#
);

/// Where a release's files are on this phone: every file pinned here comes
/// first, then its pin in the download queue, then the other device that alone
/// has its audio, which the `elsewhere` text of its storage row names. A
/// release with no files, or whose picture alone is on another device, plays
/// here as one in the cloud does.
pub(crate) fn place(
    pinned: bool,
    pinning: bool,
    elsewhere: String,
) -> Result<BridgePhoneReleasePlace, DbError> {
    if pinned {
        return Ok(BridgePhoneReleasePlace::Pinned);
    }
    if pinning {
        return Ok(BridgePhoneReleasePlace::Pinning);
    }
    Ok(match elsewhere_of_json(&elsewhere)? {
        Some(device) => BridgePhoneReleasePlace::OnAnotherDevice {
            device: BridgeOtherDevice::from_core(device),
        },
        None => BridgePhoneReleasePlace::InCloud,
    })
}

/// The release's album title.
pub(crate) fn title(album: AlbumSummary) -> Result<String, DbError> {
    Ok(album.into_row()?.process()?.title)
}

/// The album's credits.
pub(crate) fn artist_line(album: AlbumSummary) -> Result<BridgeCreditLine, DbError> {
    Ok(album.into_row()?.process()?.artist_line)
}

/// The album's cover, its primary release's, or `None` when it has none.
pub(crate) fn cover(album: AlbumSummary) -> Result<Option<BridgeImageRef>, DbError> {
    let album = album.into_row()?.process()?;
    Ok(bae_records::cover_ref(&album.primary_release_id, album.cover_version))
}

/// A row of the list's window as its read returns it: its key and its row.
type ListedRow = (OrderKey, PhoneListRow);

/// The read of the list's `window` under `filter`: its rows, and how many
/// releases come before its key.
fn phone_window_read(
    filter: BridgePhoneReleaseFilter,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<ListedRow>>, DbError> {
    let rows = phone_rows_read(filter, window)?;
    window_with_start(window, rows, |key| {
        let [key_0, key_1, key_2, key_3] = key_values(key)?;
        let statement =
            PhoneReleasesBeforeParams { pinned: filter.pinned(), key_0, key_1, key_2, key_3 };
        Ok(coven::ReadAs::new(statement, |row| row.rows_before))
    })
}

/// The read of the list's rows in `window` under `filter`, each with its key:
/// from the order's first row for a window from the top, else from the key.
fn phone_rows_read(
    filter: BridgePhoneReleaseFilter,
    window: &ListWindow,
) -> Result<coven::ReadAs<ListedRow>, DbError> {
    let (pinned, limit) = (filter.pinned(), sql_bound(window.limit));
    macro_rules! keyed {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                (OrderKey::new(vec![row.key_0, row.key_1, row.key_2, row.key_3]), row.shown)
            })
        };
    }
    Ok(match &window.from {
        None => match pinned {
            None => keyed!(PhoneReleaseTopParams { limit }),
            Some(pinned) => keyed!(PhoneKeptTopParams { pinned, limit }),
        },
        Some(from) => {
            let [key_0, key_1, key_2, key_3] = key_values(from)?;
            match pinned {
                None => {
                    keyed!(PhoneReleaseWindowParams { limit, key_0, key_1, key_2, key_3 })
                }
                Some(pinned) => {
                    keyed!(PhoneKeptWindowParams { pinned, limit, key_0, key_1, key_2, key_3 })
                }
            }
        }
    })
}

fn key_values(key: &OrderKey) -> Result<[SortValue; 4], DbError> {
    key.values_array()
        .ok_or_else(|| DbError::unreadable("a phone release list key", key.values().len()))
}

/// The window `window` of the list from what its read returned.
fn phone_window_of(
    window: &ListWindow,
    read: RowsWithStart<ListedRow>,
) -> Result<WindowRead<BridgePhoneReleaseRow>, DbError> {
    WindowRead::of(window, read, |(key, shown)| Ok((shown.record()?, key)))
}

/// Follow one window of the list under `filter`: the releases from a key of
/// its order on.
pub(crate) fn subscribe_phone_release_window(
    store: &Store,
    filter: BridgePhoneReleaseFilter,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgePhoneReleaseRow>, DbError> {
    store
        .subscribe_reconfigurable(initial, move |window| phone_window_read(filter, window))
        .process(phone_window_of)
}

/// The key of the release at `position` of the list under `filter`, or of its
/// last row when it ends before it; `None` for an empty list.
pub(crate) async fn phone_release_key_at(
    store: &Store,
    filter: BridgePhoneReleaseFilter,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let statement =
        PhoneReleaseKeyAtParams { pinned: filter.pinned(), position: sql_bound(position) };
    store
        .read(move |sql| {
            Ok(bae_store::statement_optional(&sql, &statement)?
                .map(|row| OrderKey::new(vec![row.key_0, row.key_1, row.key_2, row.key_3])))
        })
        .await
}

/// How many releases the list shows and their files' total size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PhoneReleaseCounts {
    pub(crate) releases: u64,
    pub(crate) total_size: u64,
}

/// Follow how many releases the list under `filter` shows and their files'
/// total size. The count is a query of its own, apart from the rows, because
/// every release added or removed changes it.
pub(crate) fn subscribe_phone_release_counts(
    store: &Store,
    filter: BridgePhoneReleaseFilter,
) -> coven::LiveQuery<PhoneReleaseCounts, DbError> {
    store.subscribe_row(PhoneReleaseTotalsParams { pinned: filter.pinned() }).process(|row| {
        Ok(PhoneReleaseCounts { releases: row.releases, total_size: row.total_size })
    })
}

#[cfg(test)]
#[path = "phone_releases_tests.rs"]
mod tests;
