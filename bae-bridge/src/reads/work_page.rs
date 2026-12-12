//! A work's page: one read for each part of it, the work itself, its parts,
//! the releases that perform it and the recordings of it. Each part is a
//! read of its own, since a page shows one live query for each concern.

use super::work_rows::{work_item, WorkItemOfParams};
use crate::types::{BridgeListedTrack, BridgeWorkSummary};
use bae_store::{DbError, Store};

// The parts of the work `work`, in the order its page lists them.
coven::read!(
    WorkPartsOf(work: String),
    r#"
    SELECT listed.*
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    JOIN @crate::reads::work_rows::ListedWork AS listed
      ON child.section = 0 AND listed.work_id = child.item_id
    ORDER BY child.place, child.title_key, child.item_id
"#
);

// A release as the list of a work's releases shows it: its album, its name,
// year and media, its number among its album's releases and the version of its
// cover.
coven::fragment!(
    ListedWorkRelease {
        album_title: Option<String>,
        media: json<Vec<bae_types::pressing::MediaCount>>,
        release_number: Option<i64>,
        cover_version: Option<String>,
    },
    r#"
    SELECT release.release_id, release.album_id, release.album_title, release.release_name,
           release.year, release.media, release.release_number, cover.version AS cover_version
    FROM @bae_records::records::browse_fragments::WorkReleaseRow AS release
    LEFT JOIN @bae_records::records::files::CoverVersion AS cover
           ON cover.id = release.release_id
"#
);

// The releases that perform the work `work`, in the order its page lists them.
coven::read!(
    WorkReleasesOf(work: String)
    record Vec<BridgeWorkReleaseSummary> {
        release_id = listed.release_id,
        album_id = listed.album_id,
        album_title: String = listed.album_title,
        name: crate::types::BridgeReleaseName = crate::reads::work_page::release_name(listed)?,
        media: Vec<crate::types::BridgeFactTerm> = crate::reads::work_page::media(listed),
        cover: Option<crate::types::BridgeImageRef> = crate::reads::work_page::cover(listed),
    },
    r#"
    SELECT listed.*
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    JOIN @crate::reads::work_page::ListedWorkRelease AS listed
      ON child.section = 1 AND listed.release_id = child.item_id
    ORDER BY child.place, child.title_key, child.album_id, child.album_order, child.item_id
"#
);

/// What the row calls the release: the name its person gave it, else its year
/// and media, else its number in its album, which every release has.
pub(crate) fn release_name(
    listed: ListedWorkRelease,
) -> Result<crate::types::BridgeReleaseName, DbError> {
    let year = bae_records::records::browse_fragments::release_year(listed.year)?;
    let number = bae_records::records::browse_fragments::release_number(
        &listed.release_id,
        listed.release_number,
    )?;
    let name = bae_views::album_detail::ReleaseName::of(
        listed.release_name.as_deref(),
        year,
        &listed.media,
        number,
    );
    Ok(name.into())
}

/// What the release is made of, worded.
pub(crate) fn media(listed: ListedWorkRelease) -> Vec<crate::types::BridgeFactTerm> {
    bae_types::pressing::media_terms(&listed.media)
}

/// The cover of the release a row shows; none when it has none.
pub(crate) fn cover(listed: ListedWorkRelease) -> Option<crate::types::BridgeImageRef> {
    bae_records::cover_ref(&listed.release_id, listed.cover_version)
}

// The tracks that perform the work `work`, in the order its page lists them.
coven::read!(
    WorkTracksOf(work: String),
    r#"
    SELECT listed.*
    FROM @bae_views::composer::WorkTracksOrdered(work: :work) AS shown
    JOIN @crate::reads::work_rows::ListedTrackRow AS listed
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
    WorkReleasesOfRow::records,
    Vec<BridgeWorkReleaseSummary>
);
work_part_subscription!(
    /// Follow the tracks that perform the work the request names, from none.
    subscribe_work_tracks,
    WorkTracksOfParams,
    |rows: Vec<WorkTracksOfRow>| rows.into_iter().map(|row| row.listed.record()).collect(),
    Vec<BridgeListedTrack>
);

#[cfg(test)]
#[path = "work_page_tests.rs"]
mod tests;
