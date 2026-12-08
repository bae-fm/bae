//! The library's mediums and tracks as its records state them: each
//! fragment states every public fact of the rows it reads, derived facts
//! included, for a read that selects the columns it needs. Each aggregate is
//! a subquery of its own row, so a read that leaves a column out skips its
//! work, and each subquery reads the row's release through the relation
//! fragments of [`super::place_fragments`] and [`super::export_numbers`]. A
//! track's audio is [`StoredAudioFormat`](super::track_audio::StoredAudioFormat).

// Each medium of each release, with its carrier (NULL where the source
// states none), and `sided`, `sides_before` and `medium_count` as
// [`PlacedMediums`](super::place_fragments::PlacedMediums) states them over
// its release's mediums.
coven::fragment!(
    Medium complete { side_count: i64, sided: bool, sides_before: i64, medium_count: i64 },
    r#"
    SELECT medium.id AS medium_id, medium.release_id AS medium_release_id, medium.position,
           medium.medium AS carrier, medium.side_count, medium.created_at,
           (SELECT placed.sided
            FROM @crate::records::place_fragments::PlacedMediums(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = medium.release_id)) AS placed
            WHERE placed.medium_id = medium.id) AS sided,
           (SELECT placed.sides_before
            FROM @crate::records::place_fragments::PlacedMediums(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = medium.release_id)) AS placed
            WHERE placed.medium_id = medium.id) AS sides_before,
           (SELECT placed.medium_count
            FROM @crate::records::place_fragments::PlacedMediums(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = medium.release_id)) AS placed
            WHERE placed.medium_id = medium.id) AS medium_count
    FROM release_mediums AS medium
"#
);

// Each track with its place: its own columns, its medium's position,
// carrier and number of sides, `side_kind` and `side_ordinal` as
// [`TrackPlaces`](super::place_fragments::TrackPlaces) states them, and
// `medium_track_number` and `disc` as
// [`ExportNumbers`](super::export_numbers::ExportNumbers) states `number` and
// `disc`, each over its release's mediums and tracks. It also has the credits
// it shows (its own, else its album's) and its own credits (an empty array
// for a track with none).
coven::fragment!(
    Track complete {
        duration_ms: u64,
        side_kind: String,
        side_ordinal: i64,
        medium_track_number: i64,
        disc: Option<i64>,
        own_credits: String,
    },
    r#"
    SELECT track.id AS track_id, track.release_id, track.title, track.duration_ms,
           track.stated_length_ms, track.created_at, track.position, track.medium_id,
           track.side, track.track_number,
           medium.position AS medium_position, medium.carrier, medium.side_count,
           (SELECT place.side_kind
            FROM @crate::records::place_fragments::TrackPlaces(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = track.release_id),
                places: (SELECT release_track.id, release_track.release_id,
                                release_track.medium_id, release_track.side,
                                release_track.track_number, release_track.stated_length_ms,
                                release_track.position
                         FROM tracks AS release_track
                         WHERE release_track.release_id = track.release_id)) AS place
            WHERE place.track_id = track.id) AS side_kind,
           (SELECT place.side_ordinal
            FROM @crate::records::place_fragments::TrackPlaces(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = track.release_id),
                places: (SELECT release_track.id, release_track.release_id,
                                release_track.medium_id, release_track.side,
                                release_track.track_number, release_track.stated_length_ms,
                                release_track.position
                         FROM tracks AS release_track
                         WHERE release_track.release_id = track.release_id)) AS place
            WHERE place.track_id = track.id) AS side_ordinal,
           (SELECT place.number
            FROM @crate::records::export_numbers::ExportNumbers(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = track.release_id),
                places: (SELECT release_track.id, release_track.release_id,
                                release_track.medium_id, release_track.side,
                                release_track.track_number, release_track.stated_length_ms,
                                release_track.position
                         FROM tracks AS release_track
                         WHERE release_track.release_id = track.release_id)) AS place
            WHERE place.track_id = track.id) AS medium_track_number,
           (SELECT place.disc
            FROM @crate::records::export_numbers::ExportNumbers(
                mediums: (SELECT release_medium.id, release_medium.release_id,
                                 release_medium.position, release_medium.medium,
                                 release_medium.side_count
                          FROM release_mediums AS release_medium
                          WHERE release_medium.release_id = track.release_id),
                places: (SELECT release_track.id, release_track.release_id,
                                release_track.medium_id, release_track.side,
                                release_track.track_number, release_track.stated_length_ms,
                                release_track.position
                         FROM tracks AS release_track
                         WHERE release_track.release_id = track.release_id)) AS place
            WHERE place.track_id = track.id) AS disc,
           @crate::records::credit_fragments::TrackCredits(parent: track) AS shown_credits,
           COALESCE(@crate::records::credit_fragments::TrackOwnCredits(parent: track), '[]')
               AS own_credits
    FROM tracks AS track
    JOIN @crate::records::track_fragments::Medium AS medium
      ON medium.medium_id = track.medium_id AND medium.medium_release_id = track.release_id
"#
);

// The tracks of the release `release` as [`Track`] states them, in playing
// order.
#[cfg(test)]
coven::read!(
    PlacedTracksOfRelease(release: String),
    r#"
    SELECT placed.*
    FROM @crate::records::track_fragments::Track AS placed
    WHERE placed.release_id = :release
    ORDER BY placed.position
"#
);

// The mediums of the release `release` as [`Medium`] states them, in order.
#[cfg(test)]
coven::read!(
    PlacedMediumsOfRelease(release: String) {
        sided: bool,
        sides_before: i64,
        medium_count: i64
    },
    r#"
    SELECT medium.sided, medium.sides_before, medium.medium_count
    FROM @crate::records::track_fragments::Medium AS medium
    WHERE medium.medium_release_id = :release
    ORDER BY medium.position
"#
);

// The place of the track `track` as [`Track`] states it.
#[cfg(test)]
coven::read!(
    OnePlacedTrack(track: String) {
        side_kind: String,
        side_ordinal: i64,
        medium_track_number: i64,
        disc: Option<i64>
    },
    r#"
    SELECT placed.side_kind, placed.side_ordinal, placed.medium_track_number, placed.disc
    FROM @crate::records::track_fragments::Track AS placed
    WHERE placed.track_id = :track
"#
);

#[cfg(test)]
#[path = "track_fragments_tests.rs"]
mod tests;
