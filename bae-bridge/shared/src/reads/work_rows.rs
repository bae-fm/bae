//! The work and track records that several areas show.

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
        representative_cover: Option<crate::BridgeImageRef> =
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
        duration_clock: crate::BridgeDurationClock =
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

// A track as a list that marks the current track shows it: the track, and
// what playback does with it while it is the track playback names.
coven::fragment!(
    TrackListRow
    record BridgeTrackRow {
        track,
        current: Option<crate::BridgeCurrentTrackState> =
            crate::reads::current_track::state(current),
    },
    r#"
    SELECT track.*, current.*
    FROM @crate::reads::work_rows::ListedTrackRow AS track
    LEFT JOIN @crate::reads::current_track::CurrentTrackMark AS current
           ON current.current_track_id = track.listed_track_id
"#
);

/// What playback shows of the track a document writes.
fn display(
    listed: bae_records::records::track_display::ListedTrackDocument,
) -> crate::types::BridgeTrackDisplay {
    crate::types::BridgeTrackDisplay::from_core(listed.into_parts().1)
}

/// The track's length as a clock label's fields.
fn duration_clock(
    listed: bae_records::records::track_display::ListedTrackDocument,
) -> crate::BridgeDurationClock {
    crate::BridgeDurationClock::of_length(listed.duration_ms)
}

/// The track's length, which a media browser's item states.
pub(crate) fn duration_ms(listed: bae_records::records::track_display::ListedTrackDocument) -> u64 {
    listed.duration_ms
}

/// How the row shows the person's rating of the track.
fn rating(
    listed: bae_records::records::track_display::ListedTrackDocument,
) -> crate::types::BridgeTrackRating {
    crate::types::BridgeTrackRating::from_core(listed.rating)
}

/// The cover of the release a work shows the cover of; none when no release
/// performs the work or the release has no cover.
fn cover(release: Option<String>, version: Option<String>) -> Option<crate::BridgeImageRef> {
    bae_records::cover_ref(&release?, version)
}

#[cfg(test)]
coven::read!(
    EveryTrackListRow,
    r#"
    SELECT listed.*
    FROM @crate::reads::work_rows::TrackListRow AS listed
    ORDER BY listed.listed_track_id
"#
);

#[cfg(test)]
#[path = "work_rows_tests.rs"]
mod tests;
