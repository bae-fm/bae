//! The credits records' reads spread: a track's, the composers of a work, and
//! the credit lines a release's detail lists.

// The track's own credits as a JSON array in list order, each the artist it
// shows after merges, the other name it names and its join; no row for
// a track with none.
coven::fragment!(
    TrackOwnCredits on tracks { credits: sql },
    r#"
    SELECT json_group_array(json_object(
               'id', credited.id, 'name', credited.name, 'sort_name', credited.sort_name,
               'discogs_artist_id', credited.discogs_artist_id,
               'musicbrainz_artist_id', credited.musicbrainz_artist_id,
               'created_at', credited.created_at,
               'credit_key', credit_name.name_key, 'credit_name', credit_name.name,
               'join', credit.join_phrase)
               ORDER BY credit.position) AS credits
    FROM track_people AS credit
    JOIN people AS credited
      ON credited.id = (SELECT shown_person_id FROM person_shown_as
                        WHERE person_id = credit.person_id)
    LEFT JOIN person_names AS credit_name
           ON credit_name.person_id = credit.person_id
          AND credit_name.name_key = credit.credit_key
    WHERE credit.track_id = @parent.id
    HAVING COUNT(*) > 0
"#
);

// The credits the track shows, as a JSON array: its own, else its album's.
coven::fragment!(
    TrackCredits on tracks { credits: String },
    r#"
    SELECT COALESCE(
        (SELECT @crate::records::credit_fragments::TrackOwnCredits(parent: own_track)
         FROM tracks AS own_track WHERE own_track.id = @parent.id),
        (SELECT (SELECT credited.credits
                 FROM (SELECT @crate::records::fragments::AlbumCredits(parent: album) AS credits) AS credited)
         FROM releases AS release
         JOIN albums AS album ON album.id = release.album_id
         WHERE release.id = @parent.release_id)) AS credits
"#
);

// The names of the artists credited on the work in a writing role, each once
// as the artist it shows after merges, joined by ", " in credit order; NULL
// when the work has no artists.
coven::fragment!(
    WorkComposerNames on works { composer_names: Option<String> },
    r#"
    SELECT GROUP_CONCAT(credited.name, ', ' ORDER BY credited.position) AS composer_names
    FROM (
        SELECT composer.name, MIN(writing.position) AS position
        FROM work_people AS writing
        JOIN person_shown_as AS shown_as ON shown_as.person_id = writing.person_id
        JOIN people AS composer ON composer.id = shown_as.shown_person_id
        WHERE writing.work_id = @parent.id
          AND writing.role IN (SELECT role FROM writing_credit_roles)
        GROUP BY composer.id
    ) AS credited
"#
);

impl WorkComposerNames {
    /// The names joined in credit order; `None` for a work with no composer.
    pub(crate) fn into_names(self) -> Option<String> {
        self.composer_names
    }
}

// The credits that the releases `of_releases` and the tracks `of_tracks` list:
// each release's own (`part` 0), each track's own, and the credits in a role
// other than a writing one (a work's writing credits are its composers, named
// with the work) of the works each track performs (`part` 1). `kind` is 0 for a
// track's own credits and 1 for a work's, and `track_position` and the two
// positions are the credit's places in the order a release lists them. Each
// names the artist it shows after merges and the name it prints. Each part
// starts from `of_releases` or `of_tracks`, so SQLite reads only their credits.
coven::fragment!(
    ReleaseCreditLines
    with of_releases(id TEXT), of_tracks(id TEXT, position INTEGER)
    {
        part: sql,
        track_id: sql,
        track_position: sql,
        kind: sql,
        first_position: sql,
        second_position: sql,
        credit_id: sql,
        person_id: sql,
        printed: sql,
        role: sql,
        role_words: sql,
        qualifiers: sql
    },
    r#"
    SELECT 0 AS part, NULL AS track_id,
           0 AS track_position, 0 AS kind, credit.position AS first_position,
           0 AS second_position, credit.id AS credit_id, shown.id AS person_id,
           COALESCE(printed.name, shown.name) AS printed, credit.role AS role,
           credit.role_words AS role_words, credit.qualifiers AS qualifiers
    FROM of_releases
    JOIN release_person_roles AS credit ON credit.release_id = of_releases.id
    JOIN people AS shown
      ON shown.id = (SELECT shown_person_id FROM person_shown_as
                     WHERE person_id = credit.person_id)
    LEFT JOIN person_names AS printed
           ON printed.person_id = credit.person_id AND printed.name_key = credit.credit_key
    UNION ALL
    SELECT 1, credit.track_id, track.position, 0, credit.position, 0,
           credit.id, shown.id, COALESCE(printed.name, shown.name), credit.role,
           credit.role_words, credit.qualifiers
    FROM of_tracks AS track
    JOIN track_person_roles AS credit ON credit.track_id = track.id
    JOIN people AS shown
      ON shown.id = (SELECT shown_person_id FROM person_shown_as
                     WHERE person_id = credit.person_id)
    LEFT JOIN person_names AS printed
           ON printed.person_id = credit.person_id AND printed.name_key = credit.credit_key
    UNION ALL
    SELECT 1, performed.track_id, track.position, 1, performed.position,
           credit.position, credit.id, shown.id, COALESCE(printed.name, shown.name),
           credit.role, credit.role_words, credit.qualifiers
    FROM of_tracks AS track
    JOIN track_works AS performed ON performed.track_id = track.id
    JOIN work_people AS credit ON credit.work_id = performed.work_id
    JOIN people AS shown
      ON shown.id = (SELECT shown_person_id FROM person_shown_as
                     WHERE person_id = credit.person_id)
    LEFT JOIN person_names AS printed
           ON printed.person_id = credit.person_id AND printed.name_key = credit.credit_key
    WHERE credit.role NOT IN (SELECT role FROM writing_credit_roles)
"#
);

// The credit rows of `lines`, as a JSON array. A line is one artist's credit
// with the place it sits on, in the shape [`ReleaseCreditLines`] gives; `placed`
// holds the release's tracks by playing position. An artist holds a role (with
// its qualifiers) over the tracks its lines sit on, all of them for a line
// with no track; artists holding a role over the same tracks are one row, in
// the order of their first line, and rows go in the order of their first line.
// A row whose role covers every placed track lists no tracks; any other lists
// the places it covers ([`CoveredPlaces`](super::place_fragments::CoveredPlaces)). Each row names
// the section of Details its role is listed under and its people, each with
// the id and printed name of the artist and the page `pages` gives it, none
// when it has no row there.
coven::fragment!(
    GroupedCredits
    with lines(
        part INTEGER, track_id TEXT, track_position INTEGER, kind INTEGER,
        first_position INTEGER, second_position INTEGER, credit_id TEXT, person_id TEXT,
        printed TEXT, role TEXT, role_words TEXT, qualifiers TEXT
    ), placed(
        id TEXT, position INTEGER, number INTEGER, side_kind TEXT, side_ordinal INTEGER
    ), pages(person_id TEXT, page TEXT, picture TEXT)
    { credit_rows: sql },
    r#"
    WITH ordered AS (
        SELECT lines.*,
               ROW_NUMBER() OVER (ORDER BY part, track_position, kind, first_position,
                                           second_position, credit_id) AS ord
        FROM lines),
    named AS (
        SELECT ordered.*,
               FIRST_VALUE(printed) OVER (PARTITION BY role, role_words, qualifiers,
                                                       person_id ORDER BY ord) AS held_printed
        FROM ordered),
    held AS (
        SELECT covering.grouping ->> 0 AS role, covering.grouping ->> 1 AS role_words,
               covering.grouping ->> 2 AS qualifiers, covering.grouping ->> 3 AS person_id,
               covering.first_order AS ord, covering.grouping ->> 4 AS printed,
               page.page, page.picture,
               CASE WHEN covering.names_none OR covering.covers_all THEN NULL
                    ELSE covering.places END AS tracks
        FROM @crate::records::place_fragments::CoveredPlaces(
            placed: (SELECT * FROM placed),
            covered: (SELECT json_array(named.role, named.role_words, named.qualifiers,
                                        named.person_id, named.held_printed),
                             named.track_id, named.ord
                      FROM named)) AS covering
        LEFT JOIN pages AS page ON page.person_id = covering.grouping ->> 3),
    grouped AS (
        SELECT role, role_words, qualifiers, MIN(ord) AS first_ord,
               json_group_array(json_object('id', person_id, 'name', printed, 'page', page, 'picture', picture)
                                ORDER BY ord) AS people,
               tracks
        FROM held
        GROUP BY role, role_words, qualifiers, tracks)
    SELECT json_group_array(json_object(
               'role', role, 'role_words', role_words, 'qualifiers', qualifiers,
               'section', (SELECT sections.section FROM credit_role_sections AS sections
                           WHERE sections.role = grouped.role),
               'people', json(people),
               'tracks', json(tracks)) ORDER BY first_ord)
           AS credit_rows
    FROM grouped
"#
);

// Each artist credited on the releases `of_releases`, the tracks `of_tracks` and
// the works `of_works`, once, as the artist it shows after merges.
coven::fragment!(
    PeopleCredited with of_releases(id TEXT), of_tracks(id TEXT), of_works(id TEXT)
    { named_person_id: sql },
    r#"
    WITH credited(person_id) AS (
        SELECT credit.person_id
        FROM of_releases
        CROSS JOIN release_person_roles AS credit ON credit.release_id = of_releases.id
        UNION
        SELECT credit.person_id
        FROM of_tracks AS track
        CROSS JOIN track_person_roles AS credit ON credit.track_id = track.id
        UNION
        SELECT credit.person_id
        FROM of_works CROSS JOIN work_people AS credit ON credit.work_id = of_works.id)
    SELECT DISTINCT shown_as.shown_person_id AS named_person_id
    FROM credited
    CROSS JOIN person_shown_as AS shown_as ON shown_as.person_id = credited.person_id
"#
);

// Each artist credited on the release `release`, on one of its tracks, or on a
// work that one of them performs or that such a work is part of, once, as the
// artist it shows after merges.
coven::fragment!(
    PeopleOnRelease(release: String) { named_person_id: sql },
    r#"
    WITH RECURSIVE listed(work_id) AS (
        SELECT performed.work_id
        FROM tracks AS track
        CROSS JOIN track_works AS performed ON performed.track_id = track.id
        WHERE track.release_id = :release
        UNION
        SELECT part.parent_work_id
        FROM listed JOIN work_parts AS part ON part.child_work_id = listed.work_id)
    SELECT named.named_person_id
    FROM @crate::records::credit_fragments::PeopleCredited(
        of_releases: (SELECT :release AS id),
        of_tracks: (SELECT track.id FROM tracks AS track WHERE track.release_id = :release),
        of_works: (SELECT listed.work_id FROM listed)) AS named
"#
);

// Each artist credited on the track `track`, on its release, or on a work that
// the track performs, once, as the artist it shows after merges.
coven::fragment!(
    PeopleOnTrack(track: String) { named_person_id: sql },
    r#"
    SELECT named.named_person_id
    FROM @crate::records::credit_fragments::PeopleCredited(
        of_releases: (SELECT held.release_id AS id FROM tracks AS held WHERE held.id = :track),
        of_tracks: (SELECT :track AS id),
        of_works: (SELECT performed.work_id AS id FROM track_works AS performed
                   WHERE performed.track_id = :track)) AS named
"#
);

// The credits the release's detail lists, as a JSON array of rows
// ([`GroupedCredits`]): the release's own lines, in the order the catalog
// stated them; then for each track in playing order, its own, then those of
// the works it performs, each work in the order the track performs it
// ([`ReleaseCreditLines`]). The pages of the artists are `pages`'.
coven::fragment!(
    ReleaseCredits(release: String) with pages(person_id TEXT, page TEXT, picture TEXT)
    { credit_rows: sql },
    r#"
    SELECT COALESCE(MAX(grouped.credit_rows), '[]') AS credit_rows
    FROM @crate::records::credit_fragments::GroupedCredits(
        lines: (SELECT line.part, line.track_id, line.track_position, line.kind,
                       line.first_position, line.second_position, line.credit_id,
                       line.person_id, line.printed, line.role, line.role_words,
                       line.qualifiers
                FROM @crate::records::credit_fragments::ReleaseCreditLines(
                    of_releases: (SELECT rel.id FROM releases AS rel
                                  WHERE rel.id = :release),
                    of_tracks: (SELECT track.id, track.position FROM tracks AS track
                                WHERE track.release_id = :release)) AS line),
        placed: (SELECT place.track_id, place.position, place.number, place.side_kind,
                        place.side_ordinal
                 FROM @crate::records::place_fragments::TrackPlaces(
                     mediums: (SELECT stored.*
                               FROM @crate::records::place_fragments::StoredMediums AS stored
                               WHERE stored.release_id = :release),
                     places: (SELECT stored.*
                              FROM @crate::records::place_fragments::StoredPlaces AS stored
                              WHERE stored.release_id = :release)) AS place),
        pages: (SELECT * FROM pages)) AS grouped
"#
);

// The credits that cover one track, as a JSON array of rows ([`GroupedCredits`]):
// the release's own lines, the track's own, and those of the works it performs,
// in a Musicians or Production role. Each row names no tracks, because every
// row covers this track.
coven::fragment!(
    TrackCreditsCovering complete on tracks with pages(person_id TEXT, page TEXT, picture TEXT) { credit_rows: String },
    r#"
    WITH shown AS (
        SELECT @parent.id AS id, @parent.release_id AS release_id, @parent.position AS position)
    SELECT COALESCE(MAX(grouped.credit_rows), '[]') AS credit_rows
    FROM @crate::records::credit_fragments::GroupedCredits(
        lines: (SELECT line.part, NULL, line.track_position, line.kind,
                       line.first_position, line.second_position, line.credit_id,
                       line.person_id, line.printed, line.role, line.role_words,
                       line.qualifiers
                FROM @crate::records::credit_fragments::ReleaseCreditLines(
                    of_releases: (SELECT release_id FROM shown),
                    of_tracks: (SELECT id, position FROM shown)) AS line
                WHERE line.role IN (SELECT sections.role FROM credit_role_sections AS sections
                                    WHERE sections.section <> 'other')),
        placed: (SELECT NULL, NULL, NULL, NULL, NULL WHERE 0),
        pages: (SELECT * FROM pages)) AS grouped
"#
);

// The release's credit rows without any page or picture data from the views.
#[cfg(test)]
coven::read!(
    CreditRowsOf(release: String) { credit_rows: String },
    r#"
    SELECT credits.credit_rows
    FROM @crate::records::credit_fragments::ReleaseCredits(
        release: :release,
        pages: (SELECT NULL, NULL, NULL WHERE 0)) AS credits
"#
);
