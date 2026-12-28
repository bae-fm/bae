//! The works an album's Details and a track's Credits list, each with its
//! composers.

// The composers of each work of `of_works`, each work once, as a JSON array of
// objects: each artist credited on the work in a writing role, once, as the
// artist it shows after merges, in the order of its first credit, with the page
// `pages` gives it (none when it has no row there). No row for a work with no
// composer.
coven::fragment!(
    WorkComposerPeople with of_works(id TEXT), pages(person_id TEXT, page TEXT)
    { composed_work_id: sql, composers: sql },
    r#"
    SELECT composer.work_id AS composed_work_id,
           json_group_array(json_object('id', composer.id, 'name', composer.name,
                                        'page', page.page) ORDER BY composer.position)
               AS composers
    FROM (
        SELECT writing.work_id, shown.id, shown.name, MIN(writing.position) AS position
        FROM of_works
        CROSS JOIN work_people AS writing ON writing.work_id = of_works.id
        JOIN person_shown_as AS shown_as ON shown_as.person_id = writing.person_id
        JOIN people AS shown ON shown.id = shown_as.shown_person_id
        WHERE writing.role IN (SELECT role FROM writing_credit_roles)
        GROUP BY writing.work_id, shown.id
    ) AS composer
    LEFT JOIN pages AS page ON page.person_id = composer.id
    GROUP BY composer.work_id
"#
);

// The works the tracks of a release perform, as a JSON array of rows in the
// order Details lists them: each work a track performs and each work that a
// performed work is part of, a part indented (`depth`) under the work it is a
// part of, in the work's order. A work appears under every work it is part of.
// The groups go in the playing order of the first track that performs a work in
// them (their release's own). A row names the tracks that perform its work itself, as `placed` holds
// them, and none when they are every track: a work performed only through its
// parts has none. Its composers are [`WorkComposerPeople`].
//
// Each walk goes from a work up to the works it is part of, one index search
// for each step. A walk down would have to look each part up in the list of
// the release's works, and SQLite builds such a list again at every step.
coven::fragment!(
    ReleaseWorks(release: String) with pages(person_id TEXT, page TEXT)
    { work_rows: sql },
    r#"
    WITH RECURSIVE placed AS (
        SELECT place.track_id AS id, place.position, place.number, place.side_kind,
               place.side_ordinal
        FROM @crate::records::place_fragments::TrackPlaces(
            mediums: (SELECT stored.*
                      FROM @crate::records::place_fragments::StoredMediums AS stored
                      WHERE stored.release_id = :release),
            places: (SELECT stored.*
                     FROM @crate::records::place_fragments::StoredPlaces AS stored
                     WHERE stored.release_id = :release)) AS place),
    performed AS (
        SELECT performed.work_id, track.id AS track_id, track.position AS track_position
        FROM tracks AS track
        JOIN track_works AS performed ON performed.track_id = track.id
        WHERE track.release_id = :release),
    reach(work_id, ancestor_id) AS (
        SELECT performed.work_id, performed.work_id FROM performed
        UNION
        SELECT reach.work_id, part.parent_work_id
        FROM reach JOIN work_parts AS part ON part.child_work_id = reach.ancestor_id),
    first_track(work_id, track_position) AS (
        SELECT reach.ancestor_id, MIN(performed.track_position)
        FROM reach JOIN performed ON performed.work_id = reach.work_id
        GROUP BY reach.ancestor_id),
    climbed(work_id, top_id, parent_work_id, depth, path_from_top) AS (
        SELECT first_track.work_id, first_track.work_id, NULL, 0, '/' || first_track.work_id
        FROM first_track
        UNION ALL
        SELECT climbed.work_id, part.parent_work_id,
               COALESCE(climbed.parent_work_id, part.parent_work_id), climbed.depth + 1,
               '/' || part.parent_work_id || '/' || printf('%012d', part.position)
                   || climbed.path_from_top
        FROM climbed
        JOIN work_parts AS part ON part.child_work_id = climbed.top_id
        WHERE instr(climbed.path_from_top, part.parent_work_id) = 0)
    SELECT COALESCE(json_group_array(json_object(
               'work_id', work.id, 'title', work.title, 'depth', climbed.depth,
               'parent_work_id', climbed.parent_work_id,
               'composers', json(COALESCE(composed.composers, '[]')),
               'tracks', json(CASE WHEN covering.covers_all THEN '[]'
                                   ELSE COALESCE(covering.places, '[]') END))
               ORDER BY printf('%012d', top_track.track_position) || climbed.path_from_top), '[]') AS work_rows
    FROM climbed
    CROSS JOIN works AS work ON work.id = climbed.work_id
    JOIN first_track AS top_track ON top_track.work_id = climbed.top_id
    LEFT JOIN @crate::records::work_fragments::WorkComposerPeople(
        of_works: (SELECT first_track.work_id FROM first_track),
        pages: (SELECT * FROM pages)) AS composed
      ON composed.composed_work_id = work.id
    LEFT JOIN @crate::records::place_fragments::CoveredPlaces(
        placed: (SELECT * FROM placed),
        covered: (SELECT performed.work_id, performed.track_id, performed.track_position
                  FROM performed)) AS covering
      ON covering.grouping = work.id
    WHERE NOT EXISTS (SELECT 1 FROM work_parts AS above
                      WHERE above.child_work_id = climbed.top_id)
"#
);

// The works a track performs, as a JSON array of rows in the order the track
// performs them, each with its composers ([`WorkComposerPeople`]).
coven::fragment!(
    TrackWorkRows complete on tracks with pages(person_id TEXT, page TEXT) { work_rows: String },
    r#"
    WITH own_works AS (
        SELECT DISTINCT own.work_id FROM track_works AS own WHERE own.track_id = @parent.id)
    SELECT COALESCE(json_group_array(json_object(
               'work_id', work.id, 'title', work.title,
               'composers', json(COALESCE(composed.composers, '[]'))) ORDER BY performed.position), '[]')
               AS work_rows
    FROM track_works AS performed
    JOIN works AS work ON work.id = performed.work_id
    LEFT JOIN @crate::records::work_fragments::WorkComposerPeople(
        of_works: (SELECT * FROM own_works),
        pages: (SELECT * FROM pages)) AS composed
      ON composed.composed_work_id = work.id
    WHERE performed.track_id = @parent.id
"#
);

// The sections of a release's Details that hold lists, a row for each release:
// its credit rows ([`ReleaseCredits`](super::credit_fragments::ReleaseCredits))
// and its work rows ([`ReleaseWorks`]), each artist with the page `pages`
// gives it.
coven::fragment!(
    ReleaseSections complete(release: String) with pages(person_id TEXT, page TEXT, picture TEXT) {
        sections_release_id: String,
        credit_rows: String,
        work_rows: String,
    },
    r#"
    SELECT rel.id AS sections_release_id, credited.credit_rows, worked.work_rows
    FROM releases AS rel
    JOIN @crate::records::credit_fragments::ReleaseCredits(
        release: :release, pages: (SELECT * FROM pages)) AS credited ON 1
    JOIN @crate::records::work_fragments::ReleaseWorks(
        release: :release, pages: (SELECT person_id, page FROM pages)) AS worked ON 1
    WHERE rel.id = :release
"#
);

// Where a track sits on its release, as one JSON object of the columns
// [`track_position_of`](super::release_tracks::track_position_of) reads. Each
// side is lettered among all of its release's mediums, so the places are those
// of every track of the track's release.
coven::fragment!(
    TrackPlaceOf complete on tracks {
        struct TrackPlaceDocument {
            side_kind: String,
            side_ordinal: i64,
            number: i64
        }
        track_place: json<TrackPlaceDocument>
    },
    r#"
    WITH own_mediums AS (
        SELECT stored.*
        FROM @crate::records::place_fragments::StoredMediums AS stored
        WHERE stored.release_id = @parent.release_id),
    own_places AS (
        SELECT stored.*
        FROM @crate::records::place_fragments::StoredPlaces AS stored
        WHERE stored.release_id = @parent.release_id)
    SELECT json_object('side_kind', place.side_kind, 'side_ordinal', place.side_ordinal,
                       'number', place.number) AS track_place
    FROM @crate::records::place_fragments::TrackPlaces(
        mediums: (SELECT * FROM own_mediums),
        places: (SELECT * FROM own_places)) AS place
    WHERE place.track_id = @parent.id
"#
);

// The sections of a track's Credits that hold lists, a row for each track, and
// where the track sits on its release: the works it performs
// ([`TrackWorkRows`]) and the credits that cover it
// ([`TrackCreditsCovering`](super::credit_fragments::TrackCreditsCovering)).
coven::fragment!(
    TrackSections complete with pages(person_id TEXT, page TEXT, picture TEXT) {
        sections_track_id: String,
        track_title: String,
        credit_rows: String,
        work_rows: String,
    },
    r#"
    SELECT track.id AS sections_track_id, track.title AS track_title,
           @crate::records::work_fragments::TrackPlaceOf(parent: track) AS shown_place,
           @crate::records::credit_fragments::TrackCreditsCovering(
               parent: track, pages: (SELECT * FROM pages)) AS credit_rows,
           @crate::records::work_fragments::TrackWorkRows(
               parent: track, pages: (SELECT person_id, page FROM pages)) AS work_rows
    FROM tracks AS track
"#
);

/// The place on its release of the track `track`, from the JSON object of
/// [`TrackSections`]' `shown_place` column; a track with no place on its
/// release fails.
pub fn position_of_place_json(
    track: &str,
    json: Option<&str>,
) -> Result<bae_types::mediums::TrackPosition, bae_store::DbError> {
    let what = format!("the place of track {track}");
    let json = json.ok_or_else(|| {
        bae_store::DbError::unreadable(&what, "the track has no place on its release")
    })?;
    let place: TrackPlaceDocument = serde_json::from_str(json)
        .map_err(|error| bae_store::DbError::unreadable_json(&what, json, error))?;
    let narrowed = |value: i64| {
        u32::try_from(value)
            .map_err(|_error| bae_store::DbError::unreadable(&what, format!("place value {value}")))
    };
    super::release_tracks::track_position_of(
        &place.side_kind,
        narrowed(place.side_ordinal)?,
        narrowed(place.number)?,
    )
    .map_err(|reason| bae_store::DbError::unreadable(&what, reason))
}
