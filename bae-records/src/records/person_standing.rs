//! How each artist field of a draft or of a release editor's form, and each
//! of its credits, stands to the library: a picked artist is in the library, and
//! a credit stands as the rule's answer to it says. The rule names one artist
//! for a credit whose catalog id a library artist holds, and none otherwise,
//! so a credit is in the library or new. A new credit carries the library
//! artists that go by its name, which the field suggests and never names on
//! its own. A field's own standing counts its credits': *new* for the one
//! credit of a field that adds a person, *some new* with the number of credits
//! that add one for a field of several, and *library* when none does.

coven::fragment!(
    ArtistFieldStanding complete with raw(part INTEGER, track_id TEXT, position INTEGER, assignment_kind TEXT,
        person_id TEXT, name TEXT, sort_name TEXT, musicbrainz_artist_id TEXT,
        discogs_artist_id TEXT, credit_key TEXT, credited_as TEXT, join_phrase TEXT),
        credit_answer(name_key TEXT, mb TEXT, dg TEXT, artist TEXT)
    { part: i64, track_id: Option<String>, field: String },
    r#"
    WITH suggestion AS MATERIALIZED (
            SELECT goes_by.name_key, suggested.id, suggested.name, suggested.sort_name,
                   suggested.musicbrainz_artist_id, suggested.discogs_artist_id,
                   image.version AS image_version
            FROM @crate::records::credit_rule::PeopleNamed(names: (
                     SELECT DISTINCT bae_person_name_key(typed.name) AS name_key
                     FROM raw AS typed
                     WHERE typed.assignment_kind = 'credit'
                       AND bae_person_name_key(typed.name) <> '')) AS goes_by
            JOIN people AS suggested ON suggested.id = goes_by.person_id
            LEFT JOIN @crate::records::files::PersonImageVersion AS image
                   ON image.id = suggested.id
            ), placed_standing AS (
            SELECT part, track_id, position, credit, kind, library_person_id, image_version,
                CASE WHEN kind = 'new' THEN (
                    SELECT NULLIF(json_group_array(json_object(
                        'person_id', suggestion.id, 'name', suggestion.name,
                        'sort_name', suggestion.sort_name,
                        'musicbrainz_artist_id', suggestion.musicbrainz_artist_id,
                        'discogs_artist_id', suggestion.discogs_artist_id,
                        'image_version', suggestion.image_version)
                        ORDER BY suggestion.name, suggestion.id), '[]')
                    FROM suggestion
                    WHERE suggestion.name_key = bae_person_name_key(credit_name))
                END AS suggested
                FROM (
                SELECT assignment.part, assignment.track_id, assignment.position,
                    assignment.name AS credit_name,
                    json_object('kind', assignment.assignment_kind, 'person_id',
                    assignment.person_id, 'name', CASE assignment.assignment_kind WHEN 'picked'
                    THEN picked.name WHEN 'credit' THEN assignment.name END, 'sort_name', CASE
                    assignment.assignment_kind WHEN 'picked' THEN picked.sort_name WHEN 'credit'
                    THEN assignment.sort_name END, 'musicbrainz_artist_id', CASE
                    assignment.assignment_kind WHEN 'picked' THEN picked.musicbrainz_artist_id
                    WHEN 'credit' THEN assignment.musicbrainz_artist_id END,
                    'discogs_artist_id', CASE assignment.assignment_kind WHEN 'picked' THEN
                    picked.discogs_artist_id WHEN 'credit' THEN assignment.discogs_artist_id
                    END, 'credit_key', picked_credit.name_key, 'credit_name',
                    picked_credit.name, 'credited_as', assignment.credited_as, 'join_phrase',
                    assignment.join_phrase) AS credit, CASE WHEN assignment.assignment_kind =
                    'picked' THEN 'library' WHEN answer.name_key IS NULL THEN NULL
                    WHEN answer.artist IS NULL THEN 'new' ELSE 'library' END AS kind,
                    library_person.id AS library_person_id,
                    library_image.version AS image_version
                FROM raw AS assignment
                LEFT JOIN people AS picked ON picked.id = assignment.person_id
                LEFT JOIN person_credits AS picked_credit ON picked_credit.person_id =
                    assignment.person_id AND picked_credit.name_key = assignment.credit_key
                LEFT JOIN credit_answer AS answer ON assignment.assignment_kind = 'credit' AND
                    answer.name_key = bae_person_name_key(assignment.name) AND answer.mb IS
                    assignment.musicbrainz_artist_id AND answer.dg IS
                    assignment.discogs_artist_id
                LEFT JOIN people AS library_person ON library_person.id =
                    CASE assignment.assignment_kind WHEN 'picked' THEN assignment.person_id
                    ELSE json_extract(answer.artist, '$.person_id') END
                LEFT JOIN @crate::records::files::PersonImageVersion AS library_image
                    ON library_image.id = library_person.id
            )
            ), field_counts AS (
            SELECT part, track_id, COUNT(*) AS total, SUM(kind = 'new') AS new_count,
                json_group_array(json_object('credit', json(credit), 'kind', kind,
                'library_person_id', library_person_id, 'image_version', image_version,
                'suggested', json(suggested)) ORDER BY position) AS credits
            FROM placed_standing
            GROUP BY part, track_id
    )
    SELECT part, track_id, json_object('kind', CASE WHEN total = 1 AND new_count = 1 THEN 'new'
            WHEN new_count = 0 THEN 'library' ELSE 'some_new' END, 'count', CASE
            WHEN (total = 1 AND new_count = 1) OR new_count = 0 THEN NULL ELSE new_count END,
            'credits', json(credits)) AS field
    FROM field_counts
"#);

impl ArtistFieldStanding {
    /// The part of the draft the field is of (0 for the album's artists, 1 for
    /// an explicit track's), the track's id for part 1, and the field's JSON.
    pub fn into_columns(self) -> (i64, Option<String>, String) {
        (self.part, self.track_id, self.field)
    }
}
