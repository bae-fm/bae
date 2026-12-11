//! A work's page: one read for each part of it, the work itself, its parts,
//! the releases that perform it and the recordings of it. Each part is a
//! read of its own, since a page shows one live query for each concern.

use super::work_rows::{WorkItemOfParams, WorkItemOfRow};
use bae_records::records::browse_fragments::WorkReleaseRow;
use bae_store::{DbError, Store};

// The parts of the work `work`, in the order its page lists them.
coven::read!(
    WorkPartsOf(work: String)
    record Vec<BridgeWorkSummary> {
        work_id = listed.work_id,
        title = listed.title,
        composer_names = listed.composers,
        representative_cover: Option<crate::types::BridgeImageRef> =
            crate::reads::work_rows::cover(listed),
    },
    r#"
    SELECT listed.*
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    JOIN @crate::reads::work_rows::ListedWork AS listed
      ON child.section = 0 AND listed.work_id = child.item_id
    ORDER BY child.place, child.title_key, child.item_id
"#
);

// The releases that perform the work `work`, in the order its page lists
// them, each with the version of its cover.
coven::read!(
    WorkReleasesOf(work: String) { cover_version: Option<String> }
    record Vec<BridgeWorkReleaseSummary> {
        release_id: String = crate::reads::work_page::release_id(release)?,
        album_id: String = crate::reads::work_page::album_id(release)?,
        album_title: String = crate::reads::work_page::album_title(release)?,
        name: crate::types::BridgeReleaseName = crate::reads::work_page::name(release)?,
        media: Vec<crate::types::BridgeFactTerm> = crate::reads::work_page::media(release)?,
        cover: Option<crate::types::BridgeImageRef> = crate::reads::work_page::cover(release, cover_version)?,
    },
    r#"
    SELECT release.*, cover.version AS cover_version
    FROM @bae_records::records::browse_fragments::WorkChildren(work: :work) AS child
    JOIN @bae_records::records::browse_fragments::WorkReleaseRow AS release
      ON child.section = 1 AND release.release_id = child.item_id
    LEFT JOIN @bae_records::records::files::CoverVersion AS cover
           ON cover.id = release.release_id
    ORDER BY child.place, child.title_key, child.album_id, child.album_order, child.item_id
"#
);

/// The id of the release a row shows.
pub(crate) fn release_id(release: WorkReleaseRow) -> Result<String, DbError> {
    Ok(release.into_release()?.release_id)
}

/// The id of the album of the release a row shows.
pub(crate) fn album_id(release: WorkReleaseRow) -> Result<String, DbError> {
    Ok(release.into_release()?.album_id)
}

/// The title of the album of the release a row shows.
pub(crate) fn album_title(release: WorkReleaseRow) -> Result<String, DbError> {
    Ok(release.into_release()?.album_title)
}

/// What the row calls the release: its name, else its year and media, else its
/// number in its album.
pub(crate) fn name(release: WorkReleaseRow) -> Result<crate::types::BridgeReleaseName, DbError> {
    let release = release.into_release()?;
    let name = bae_views::album_detail::ReleaseName::of(
        release.release_name.as_deref(),
        release.year,
        &release.media,
        release.release_number,
    );
    Ok(name.into())
}

/// What the release is made of, worded.
pub(crate) fn media(release: WorkReleaseRow) -> Result<Vec<crate::types::BridgeFactTerm>, DbError> {
    Ok(bae_types::pressing::media_terms(&release.into_release()?.media))
}

/// The cover of the release a row shows; none when it has none.
pub(crate) fn cover(
    release: WorkReleaseRow,
    version: Option<String>,
) -> Result<Option<crate::types::BridgeImageRef>, DbError> {
    Ok(bae_records::cover_ref(&release.into_release()?.release_id, version))
}

// A track as every list of tracks shows it, with the rating the person gave
// it.
coven::fragment!(
    ListedTrackRow { listed: json<bae_records::records::track_display::ListedTrackDocument> },
    r#"
    SELECT track.listed_track_id, track.listed
    FROM @bae_records::records::track_display::ListedTracks(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS track
"#
);

// The tracks that perform the work `work`, in the order its page lists them.
coven::read!(
    WorkTracksOf(work: String)
    record Vec<BridgeListedTrack> {
        track_id = listed.listed_track_id,
        display: crate::types::BridgeTrackDisplay = crate::reads::work_page::display(listed),
        duration_clock: crate::types::BridgeDurationClock =
            crate::reads::work_page::duration_clock(listed),
        rating: crate::types::BridgeTrackRating = crate::reads::work_page::rating(listed),
    },
    r#"
    SELECT listed.*
    FROM @bae_records::records::browse_fragments::WorkPerformances AS shown
    JOIN @bae_records::records::browse_fragments::TrackWorkLink AS link
      ON link.link_id = shown.link_id
    JOIN @crate::reads::work_page::ListedTrackRow AS listed
      ON listed.listed_track_id = link.track_id
    WHERE shown.work_id = :work
    ORDER BY shown.title_key, shown.album_id, shown.album_order, shown.release_id,
             link.track_position, link.position
"#
);

/// What playback shows of the track a document writes.
pub(crate) fn display(listed: ListedTrackRow) -> crate::types::BridgeTrackDisplay {
    crate::types::BridgeTrackDisplay::from_core(listed.listed.into_parts().1)
}

/// The track's length as a clock label's fields.
pub(crate) fn duration_clock(listed: ListedTrackRow) -> crate::types::BridgeDurationClock {
    crate::types::BridgeDurationClock::of_length(listed.listed.duration_ms)
}

/// How the row shows the person's rating of the track.
pub(crate) fn rating(listed: ListedTrackRow) -> crate::types::BridgeTrackRating {
    crate::types::BridgeTrackRating::from_core(listed.listed.rating)
}

/// A subscription to one part of a work's page: it shows nothing until the
/// request names a work. `$read` builds the part's read of the work, and the
/// part's rows become the value `$records` builds.
macro_rules! work_part_subscription {
    ($(#[$meta:meta])* $name:ident, $read:ident, $row:ident, $value:ty) => {
        $(#[$meta])*
        pub(crate) fn $name(
            store: &Store,
        ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<$value>, DbError> {
            store
                .subscribe_reconfigurable(None::<String>, |work| {
                    Ok(coven::Maybe::new(work.clone(), |work| $read { work: work.clone() }))
                })
                .process(|_, rows| {
                    let value = rows.map(|(_, rows)| $row::records(rows));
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
        .process(|_, rows| {
            let head = rows.map(|(_, rows)| WorkItemOfRow::records(rows));
            Ok(head.transpose()?.flatten())
        })
}

work_part_subscription!(
    /// Follow the parts of the work the request names, from none.
    subscribe_work_parts,
    WorkPartsOfParams,
    WorkPartsOfRow,
    Vec<BridgeWorkSummary>
);
work_part_subscription!(
    /// Follow the releases that perform the work the request names, from none.
    subscribe_work_releases,
    WorkReleasesOfParams,
    WorkReleasesOfRow,
    Vec<BridgeWorkReleaseSummary>
);
work_part_subscription!(
    /// Follow the tracks that perform the work the request names, from none.
    subscribe_work_tracks,
    WorkTracksOfParams,
    WorkTracksOfRow,
    Vec<BridgeListedTrack>
);

#[cfg(test)]
#[path = "work_page_tests.rs"]
mod tests;
