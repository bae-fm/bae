//! The library's mediums and tracks as its records state them: each
//! fragment states every public fact of the rows it reads, derived facts
//! included, for a read that selects the columns it needs. Each aggregate is
//! a subquery of its own row, so a read that leaves a column out skips its
//! work. A track's audio is
//! [`StoredAudioFormat`](super::track_audio::StoredAudioFormat).

// Each medium of each release, with its carrier (NULL where the source
// states none), whether it is played side by side
// ([`SidedCarriers`](super::place_fragments::SidedCarriers)), how many sides
// of its release's sided mediums come before it, and how many mediums its
// release holds.
coven::fragment!(
    Medium complete { side_count: i64, sided: bool, sides_before: i64, medium_count: i64 },
    r#"
    SELECT medium.id AS medium_id, medium.release_id AS medium_release_id, medium.position,
           medium.medium AS carrier, medium.side_count, medium.created_at,
           COALESCE(medium.medium IN (
                        SELECT sided.carrier
                        FROM @crate::records::place_fragments::SidedCarriers AS sided), 0)
               AS sided,
           (SELECT COALESCE(SUM(earlier.side_count), 0)
            FROM release_mediums AS earlier
            WHERE earlier.release_id = medium.release_id
              AND earlier.position < medium.position
              AND earlier.medium IN (
                  SELECT sided.carrier
                  FROM @crate::records::place_fragments::SidedCarriers AS sided))
               AS sides_before,
           (SELECT COUNT(*) FROM release_mediums AS counted
            WHERE counted.release_id = medium.release_id) AS medium_count
    FROM release_mediums AS medium
"#
);

// Each track with its place: its own columns, its medium's position,
// carrier and number of sides, and the side it shows under. A track on a
// medium played side by side is on a lettered side, the letters counting the
// sides of its release's sided mediums in order (`side_kind` `sided`); a
// track on another medium is on a numbered disc where its release holds more
// than one medium (`disc`), and only a number otherwise (`flat`).
// `side_ordinal` is the side's number among the sided sides, the disc's
// number, or zero. A surface that knows discs and track numbers but no sides
// numbers the track `medium_track_number`, its place among its medium's
// tracks in playing order, under `disc`, its medium's position where its
// release holds more than one medium. It also has the credits it shows (its
// own, else its album's) and its own credits (an empty array for a track
// with none).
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
           CASE WHEN medium.sided THEN 'sided'
                WHEN medium.medium_count > 1 THEN 'disc'
                ELSE 'flat' END AS side_kind,
           CASE WHEN medium.sided THEN medium.sides_before + track.side
                WHEN medium.medium_count > 1 THEN medium.position
                ELSE 0 END AS side_ordinal,
           (SELECT COUNT(*) FROM tracks AS earlier
            WHERE earlier.release_id = track.release_id
              AND earlier.medium_id = track.medium_id
              AND earlier.position <= track.position) AS medium_track_number,
           CASE WHEN medium.medium_count > 1 THEN medium.position END AS disc,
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

#[cfg(test)]
#[path = "track_fragments_tests.rs"]
mod tests;
