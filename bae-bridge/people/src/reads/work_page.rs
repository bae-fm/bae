//! A work's page: one read for each part of it, the work itself, its parts,
//! the releases that perform it and the recordings of it. Each part is a
//! read of its own, since a page shows one live query for each concern.

use super::work_rows::{work_item, WorkItemOfParams};
use crate::types::{BridgeTrackRow, BridgeWorkChild, BridgeWorkSummary};
use bae_store::list_windows::sql_bound;
use bae_store::query::to_u64;
use bae_store::{DbError, ListPage, Store};

// The parts of the work `work`, in the order its page lists them.
coven::read!(
    WorkPartsOf(work: String),
    r#"
    SELECT listed.*
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    JOIN @bae_bridge_shared::reads::work_rows::ListedWork AS listed
      ON child.section = 0 AND listed.work_id = child.item_id
    ORDER BY child.place, child.title_key, child.item_id
"#
);

// A release as the list of a work's releases shows it: its album, its name,
// year and media, its number among its album's releases and the version of its
// cover. The version is a subquery, not a join, so that a read that left-joins
// releases keeps its own index instead of building every release's row first.
coven::fragment!(
    ListedWorkRelease {
        album_title: Option<String>,
        media: json<Vec<bae_types::pressing::MediaCount>>,
        release_number: Option<i64>,
        cover_version: Option<String>,
    }
    record BridgeWorkReleaseSummary {
        release_id,
        album_id,
        album_title: String = album_title,
        name: crate::types::BridgeReleaseName =
            crate::reads::work_page::release_name(
                release_id, release_name, year, media, release_number
            )?,
        media: Vec<bae_bridge_shared::BridgeFactTerm> = crate::reads::work_page::media(media),
        cover: Option<bae_bridge_shared::BridgeImageRef> =
            crate::reads::work_page::cover(release_id, cover_version),
    },
    r#"
    SELECT release.release_id, release.album_id, release.album_title, release.release_name,
           release.year, release.media, release.release_number,
           (SELECT cover.version
            FROM @bae_records::records::files::CoverVersion AS cover
            WHERE cover.id = release.release_id) AS cover_version
    FROM @bae_records::records::browse_fragments::WorkReleaseRow AS release
"#
);

// The releases that perform the work `work`, in the order its page lists them.
coven::read!(
    WorkReleasesOf(work: String),
    r#"
    SELECT listed.*
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    JOIN @crate::reads::work_page::ListedWorkRelease AS listed
      ON child.section = 1 AND listed.release_id = child.item_id
    ORDER BY child.place, child.title_key, child.album_id, child.album_order, child.item_id
"#
);

// The children of the work `work` at the places from `offset`, at most
// `limit`, in their order: its parts, then the releases that perform it, each
// with what it shows.
coven::read!(
    WorkChildRows(work: String, offset: i64, limit: i64),
    r#"
    SELECT child.*, part.*, release.*
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedWork AS part
           ON child.section = 0 AND part.work_id = child.item_id
    LEFT JOIN @crate::reads::work_page::ListedWorkRelease AS release
           ON child.section = 1 AND release.release_id = child.item_id
    ORDER BY child.section, child.place, child.title_key, child.album_id, child.album_order,
             child.item_id
    LIMIT :limit OFFSET :offset
"#
);

// How many children the work `work` has.
coven::read!(
    WorkChildCount(work: String) { children: i64 },
    r#"
    SELECT COUNT(*) AS children
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
"#
);

/// The child of a work that a row shows.
fn work_child(row: WorkChildRowsRow) -> Result<BridgeWorkChild, DbError> {
    let missing = || DbError::unreadable("a work child with nothing to show", row.child.clone());
    Ok(if row.child.is_part()? {
        BridgeWorkChild::Part { work: row.part.clone().ok_or_else(missing)?.record()? }
    } else {
        BridgeWorkChild::Release { release: row.release.clone().ok_or_else(missing)?.record()? }
    })
}

/// Follow one page of the work `work`'s children: the children at the page's
/// places as each write leaves them, as a media browser lists them.
pub(crate) fn subscribe_work_child_page(
    store: &Store,
    work: &str,
    page: ListPage,
) -> coven::LiveQuery<Vec<BridgeWorkChild>, DbError> {
    let statement = WorkChildRowsParams {
        work: work.to_string(),
        offset: sql_bound(page.offset),
        limit: sql_bound(page.limit),
    };
    store.subscribe(statement).process(|rows| rows.into_iter().map(work_child).collect())
}

/// Follow how many children the work `work` has. The count runs as a separate
/// query from the pages' rows.
pub(crate) fn subscribe_work_child_count(
    store: &Store,
    work: &str,
) -> coven::LiveQuery<u64, DbError> {
    store
        .subscribe_row(WorkChildCountParams { work: work.to_string() })
        .process(|row| to_u64(row.children, "a count"))
}

/// What the row calls the release: the name its person gave it, else its year
/// and media, else its number in its album, which every release has.
pub(crate) fn release_name(
    release_id: String,
    name: Option<String>,
    year: Option<i64>,
    media: Vec<bae_types::pressing::MediaCount>,
    number: Option<i64>,
) -> Result<crate::types::BridgeReleaseName, DbError> {
    let year = bae_records::records::browse_fragments::release_year(year)?;
    let number = bae_records::records::browse_fragments::release_number(&release_id, number)?;
    let name = bae_views::album_detail::ReleaseName::of(name.as_deref(), year, &media, number);
    Ok(name.into())
}

/// What the release is made of, worded.
pub(crate) fn media(
    media: Vec<bae_types::pressing::MediaCount>,
) -> Vec<bae_bridge_shared::BridgeFactTerm> {
    bae_types::pressing::media_terms(&media)
}

/// The cover of the release a row shows; none when it has none.
pub(crate) fn cover(
    release_id: String,
    version: Option<String>,
) -> Option<bae_bridge_shared::BridgeImageRef> {
    bae_records::cover_ref(&release_id, version)
}

// The tracks that perform the work `work`, in the order its page lists them,
// each marked while it is the current track.
coven::read!(
    WorkTracksOf(work: String),
    r#"
    SELECT listed.*
    FROM @bae_views::composer::WorkTracksOrdered(work: :work) AS shown
    JOIN @bae_bridge_shared::reads::work_rows::TrackListRow AS listed
      ON listed.listed_track_id = shown.track_id
    ORDER BY shown.place
"#
);

// How many parts the work `work` has, how many releases perform it and how many
// tracks, which decide the sections its page shows.
coven::read!(
    WorkSectionsOf(work: String) { parts: i64, releases: i64, tracks: i64 }
    record Option<BridgeWorkSections> {
        child_work_count: u64 = checked parts,
        release_count: u64 = checked releases,
        track_count: u64 = checked tracks,
    },
    r#"
    SELECT (SELECT COUNT(*)
            FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
            WHERE child.section = 0) AS parts,
           (SELECT COUNT(*)
            FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
            WHERE child.section = 1) AS releases,
           (SELECT COUNT(*)
            FROM @bae_records::records::browse_fragments::WorkPerformances AS shown
            JOIN @bae_records::records::browse_fragments::TrackWorkLink AS link
              ON link.link_id = shown.link_id
            WHERE shown.work_id = :work) AS tracks
"#
);

/// A subscription to one part of a work's page: it shows nothing until the
/// request names a work. `$read` builds the part's read of the work, and
/// `$shown` makes the part's value of the read's rows.
macro_rules! work_part_subscription {
    ($(#[$meta:meta])* $name:ident, $read:ident, $shown:expr, $value:ty) => {
        $(#[$meta])*
        pub(crate) fn $name(
            store: &Store,
        ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<$value>, DbError> {
            store
                .subscribe_reconfigurable(None::<String>, |work| {
                    Ok(coven::Maybe::new(work.clone(), |work| $read { work: work.clone() }))
                })
                .process(|_, rows| {
                    let value = rows.map(|(_, rows)| $shown(rows));
                    Ok(value.transpose()?)
                })
        }
    };
}

/// Follow the work the request names, from none; the value is none for a work
/// the library does not hold.
pub(crate) fn subscribe_work_head(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<crate::types::BridgeWorkSummary>, DbError>
{
    store
        .subscribe_reconfigurable(None::<String>, |work| {
            Ok(coven::Maybe::new(work.clone(), |work| WorkItemOfParams { work: work.clone() }))
        })
        .process(|_, rows| work_item(rows.and_then(|(_, rows)| rows.into_iter().next())))
}

/// Follow the sizes of the sections of the page of the work the request names,
/// from none.
pub(crate) fn subscribe_work_sections(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeWorkSections>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |work| {
            Ok(coven::Maybe::new(work.clone(), |work| WorkSectionsOfParams { work: work.clone() }))
        })
        .process(|_, rows| {
            let sections = rows.map(|(_, rows)| WorkSectionsOfRow::records(rows));
            Ok(sections.transpose()?.flatten())
        })
}

work_part_subscription!(
    /// Follow the parts of the work the request names, from none.
    subscribe_work_parts,
    WorkPartsOfParams,
    |rows: Vec<WorkPartsOfRow>| rows.into_iter().map(|row| row.listed.record()).collect(),
    Vec<BridgeWorkSummary>
);
work_part_subscription!(
    /// Follow the releases that perform the work the request names, from none.
    subscribe_work_releases,
    WorkReleasesOfParams,
    |rows: Vec<WorkReleasesOfRow>| rows.into_iter().map(|row| row.listed.record()).collect(),
    Vec<BridgeWorkReleaseSummary>
);
work_part_subscription!(
    /// Follow the tracks that perform the work the request names, from none.
    subscribe_work_tracks,
    WorkTracksOfParams,
    |rows: Vec<WorkTracksOfRow>| rows.into_iter().map(|row| row.listed.record()).collect(),
    Vec<BridgeTrackRow>
);

#[cfg(test)]
#[path = "work_page_tests.rs"]
mod tests;
