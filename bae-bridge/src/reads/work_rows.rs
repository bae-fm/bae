//! A work and a track as their rows show them.

use bae_store::{DbError, Store};

// A work as a row shows it: its id and title, its composers' names joined in
// credit order, the release whose cover it shows and that cover's version. The
// version is a subquery, not a join, so that a read that left-joins works keeps
// its own index instead of building every work's row first.
coven::fragment!(
    ListedWork {
        composers: Option<String>,
        cover_version: Option<String>,
    }
    record BridgeWorkSummary {
        work_id,
        title,
        composer_names = composers,
        representative_cover: Option<bae_bridge_shared::BridgeImageRef> =
            crate::reads::work_rows::cover(representative_release_id, cover_version),
    },
    r#"
    SELECT work.work_id, work.title, work.composers, work.representative_release_id,
           (SELECT cover.version
            FROM @bae_records::records::files::CoverVersion AS cover
            WHERE cover.id = work.representative_release_id) AS cover_version
    FROM @bae_records::records::browse_fragments::WorkSummary AS work
"#
);

// A track as every list of tracks shows it, with the rating the person gave
// it.
coven::fragment!(
    ListedTrackRow { listed: json<bae_records::records::track_display::ListedTrackDocument> }
    record BridgeListedTrack {
        track_id = listed_track_id,
        display: crate::types::BridgeTrackDisplay = crate::reads::work_rows::display(listed),
        duration_clock: bae_bridge_shared::BridgeDurationClock =
            crate::reads::work_rows::duration_clock(listed),
        duration_ms: u64 = crate::reads::work_rows::duration_ms(listed),
        rating: crate::types::BridgeTrackRating = crate::reads::work_rows::rating(listed),
    },
    r#"
    SELECT track.listed_track_id, track.listed
    FROM @bae_records::records::track_display::ListedTracks(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS track
"#
);

/// What playback shows of the track a document writes.
pub(crate) fn display(
    listed: bae_records::records::track_display::ListedTrackDocument,
) -> crate::types::BridgeTrackDisplay {
    crate::types::BridgeTrackDisplay::from_core(listed.into_parts().1)
}

/// The track's length as a clock label's fields.
pub(crate) fn duration_clock(
    listed: bae_records::records::track_display::ListedTrackDocument,
) -> bae_bridge_shared::BridgeDurationClock {
    bae_bridge_shared::BridgeDurationClock::of_length(listed.duration_ms)
}

/// The track's length, which a media browser's item states.
pub(crate) fn duration_ms(listed: bae_records::records::track_display::ListedTrackDocument) -> u64 {
    listed.duration_ms
}

/// How the row shows the person's rating of the track.
pub(crate) fn rating(
    listed: bae_records::records::track_display::ListedTrackDocument,
) -> crate::types::BridgeTrackRating {
    crate::types::BridgeTrackRating::from_core(listed.rating)
}

// The work `work` as a media browser's item shows it; no row for a work the
// library does not hold.
coven::read!(
    WorkItemOf(work: String),
    r#"
    SELECT listed.*
    FROM @crate::reads::work_rows::ListedWork AS listed
    WHERE listed.work_id = :work
"#
);

/// The cover of the release a work shows the cover of; none when no release
/// performs the work or the release has no cover.
pub(crate) fn cover(
    release: Option<String>,
    version: Option<String>,
) -> Option<bae_bridge_shared::BridgeImageRef> {
    bae_records::cover_ref(&release?, version)
}

/// The work a [`WorkItemOf`] read found; `None` when it found none.
pub(crate) fn work_item(
    row: Option<WorkItemOfRow>,
) -> Result<Option<crate::types::BridgeWorkSummary>, DbError> {
    Ok(row.map(|row| row.listed.record()).transpose()?)
}

/// One work as a media browser's item shows it, read once; `None` for a work
/// the library does not hold.
pub async fn find_work_item(
    store: &Store,
    work: &str,
) -> Result<Option<crate::types::BridgeWorkSummary>, DbError> {
    let rows = store.read_rows(WorkItemOfParams { work: work.to_string() }).await?;
    work_item(rows.into_iter().next())
}

#[cfg(test)]
#[path = "work_rows_tests.rs"]
mod tests;
