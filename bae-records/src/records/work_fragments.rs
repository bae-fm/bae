//! The works an album's Details and a track's Credits list, each with its
//! composers.

// The composers of a work, as a JSON array of objects: each artist credited on
// the work in a writing role, once, as the artist it shows after merges, in the
// order of its first credit, with the page `pages` gives it (none when it has no
// row there). `[]` for a work with no composer.
coven::fragment!(
    WorkComposerPeople on works with pages(artist_id TEXT, page TEXT, picture TEXT) { composers: String },
    r#"
    SELECT COALESCE((
        SELECT json_group_array(json_object(
                   'id', composer.id, 'name', composer.name,
                   'page', (SELECT page.page FROM pages AS page WHERE page.artist_id = composer.id),
                   'picture', (SELECT page.picture FROM pages AS page WHERE page.artist_id = composer.id))
                   ORDER BY composer.position)
        FROM (
            SELECT shown.id, shown.name, MIN(writing.position) AS position
            FROM work_artists AS writing
            JOIN artist_shown_as AS shown_as ON shown_as.artist_id = writing.artist_id
            JOIN artists AS shown ON shown.id = shown_as.shown_artist_id
            WHERE writing.work_id = @parent.id
              AND writing.role IN (SELECT role FROM writing_credit_roles)
            GROUP BY shown.id
        ) AS composer), '[]') AS composers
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
coven::fragment!(
    ReleaseWorks on releases with pages(artist_id TEXT, page TEXT, picture TEXT) { work_rows: String },
    r#"
    WITH RECURSIVE shown AS (SELECT @parent.id AS id),
    own_mediums AS (
        SELECT medium.id, medium.release_id, medium.position, medium.medium, medium.side_count
        FROM release_mediums AS medium
        WHERE medium.release_id = (SELECT id FROM shown)),
    own_places AS (
        SELECT held.id, held.release_id, held.medium_id, held.side, held.track_number,
               held.stated_length_ms, held.position
        FROM tracks AS held
        WHERE held.release_id = (SELECT id FROM shown)),
    placed AS (
        SELECT place.track_id AS id, place.position, place.number, place.side_kind,
               place.side_ordinal
        FROM @crate::records::place_fragments::TrackPlaces(
            mediums: (SELECT * FROM own_mediums),
            places: (SELECT * FROM own_places)) AS place),
    performed AS (
        SELECT performed.work_id, track.id AS track_id, track.position AS track_position
        FROM tracks AS track
        JOIN track_works AS performed ON performed.track_id = track.id
        WHERE track.release_id = (SELECT id FROM shown)),
    listed(work_id) AS (
        SELECT work_id FROM performed
        UNION
        SELECT part.parent_work_id
        FROM listed JOIN work_parts AS part ON part.child_work_id = listed.work_id),
    reach(ancestor_id, work_id) AS (
        SELECT work_id, work_id FROM listed
        UNION
        SELECT reach.ancestor_id, part.child_work_id
        FROM reach JOIN work_parts AS part ON part.parent_work_id = reach.work_id
        WHERE part.child_work_id IN (SELECT work_id FROM listed)),
    first_track(work_id, track_position) AS (
        SELECT reach.ancestor_id, MIN(performed.track_position)
        FROM reach JOIN performed ON performed.work_id = reach.work_id
        GROUP BY reach.ancestor_id),
    tree(work_id, depth, sort_path) AS (
        SELECT listed.work_id, 0,
               printf('%012d', first_track.track_position) || '/' || listed.work_id
        FROM listed
        JOIN first_track ON first_track.work_id = listed.work_id
        WHERE NOT EXISTS (SELECT 1 FROM work_parts AS above
                          WHERE above.child_work_id = listed.work_id
                            AND above.parent_work_id IN (SELECT work_id FROM listed))
        UNION ALL
        SELECT part.child_work_id, tree.depth + 1,
               tree.sort_path || '/' || printf('%012d', part.position) || '/' || part.child_work_id
        FROM tree
        JOIN work_parts AS part ON part.parent_work_id = tree.work_id
        WHERE part.child_work_id IN (SELECT work_id FROM listed)
          AND instr(tree.sort_path, part.child_work_id) = 0)
    SELECT COALESCE(json_group_array(json_object(
               'work_id', work.id, 'title', work.title, 'depth', tree.depth,
               'composers', json(@crate::records::work_fragments::WorkComposerPeople(
                   parent: work, pages: (SELECT * FROM pages))),
               'tracks', json(CASE
                   WHEN (SELECT COUNT(DISTINCT own.track_id) FROM performed AS own
                         WHERE own.work_id = work.id) = (SELECT COUNT(*) FROM placed)
                   THEN '[]'
                   ELSE (SELECT covering.places
                         FROM @crate::records::place_fragments::CoveredPlaces(
                             placed: (SELECT * FROM placed),
                             covered: (SELECT own.track_id FROM performed AS own
                                       WHERE own.work_id = work.id)) AS covering)
               END)) ORDER BY tree.sort_path), '[]') AS work_rows
    FROM tree
    JOIN works AS work ON work.id = tree.work_id
"#
);

// The works a track performs, as a JSON array of rows in the order the track
// performs them, each with its composers ([`WorkComposerPeople`]).
coven::fragment!(
    TrackWorkRows on tracks with pages(artist_id TEXT, page TEXT, picture TEXT) { work_rows: String },
    r#"
    SELECT COALESCE(json_group_array(json_object(
               'work_id', work.id, 'title', work.title,
               'composers', json(@crate::records::work_fragments::WorkComposerPeople(
                   parent: work, pages: (SELECT * FROM pages)))) ORDER BY performed.position), '[]')
               AS work_rows
    FROM track_works AS performed
    JOIN works AS work ON work.id = performed.work_id
    WHERE performed.track_id = @parent.id
"#
);

// The sections of a release's Details that hold lists, a row for each release:
// its credit rows ([`ReleaseCredits`](super::credit_fragments::ReleaseCredits))
// and its work rows ([`ReleaseWorks`]), each artist with the page `pages`
// gives it.
coven::fragment!(
    ReleaseSections with pages(artist_id TEXT, page TEXT, picture TEXT) {
        sections_release_id: String,
        credit_rows: String,
        work_rows: String,
    },
    r#"
    SELECT rel.id AS sections_release_id,
           @crate::records::credit_fragments::ReleaseCredits(
               parent: rel, pages: (SELECT * FROM pages)) AS credit_rows,
           @crate::records::work_fragments::ReleaseWorks(
               parent: rel, pages: (SELECT * FROM pages)) AS work_rows
    FROM releases AS rel
"#
);

// Where a track sits on its release, as one JSON object of the columns
// [`track_position_of`](super::release_tracks::track_position_of) reads. Each
// side is lettered among all of its release's mediums, so the places are those
// of every track of the track's release.
coven::fragment!(
    TrackPlaceOf on tracks {
        struct TrackPlaceDocument {
            side_kind: String,
            side_ordinal: i64,
            number: i64
        }
        track_place: json<TrackPlaceDocument>
    },
    r#"
    WITH own_mediums AS (
        SELECT medium.id, medium.release_id, medium.position, medium.medium, medium.side_count
        FROM release_mediums AS medium
        WHERE medium.release_id = @parent.release_id),
    own_places AS (
        SELECT held.id, held.release_id, held.medium_id, held.side, held.track_number,
               held.stated_length_ms, held.position
        FROM tracks AS held
        WHERE held.release_id = @parent.release_id)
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
    TrackSections with pages(artist_id TEXT, page TEXT, picture TEXT) {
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
               parent: track, pages: (SELECT * FROM pages)) AS work_rows
    FROM tracks AS track
"#
);

impl ReleaseSections {
    /// The release's credit rows and work rows, read from their documents.
    pub fn decoded(
        &self,
    ) -> Result<
        (Vec<super::details_rows::DbDetailsCredit>, Vec<super::details_rows::DbDetailsWork>),
        bae_store::DbError,
    > {
        Ok((
            super::details_rows::details_credits_of_json(&self.credit_rows.credit_rows)?,
            super::details_rows::details_works_of_json(&self.work_rows.work_rows)?,
        ))
    }
}

/// A track's Credits as its fragment reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbTrackSections {
    pub track_id: String,
    pub title: String,
    /// The track's position label on its release: "A1", or its number.
    pub position_text: String,
    pub works: Vec<super::details_rows::DbTrackWork>,
    pub credits: Vec<super::details_rows::DbDetailsCredit>,
}

impl TrackSections {
    /// The track's title, works and credit rows, read from their documents.
    pub fn decoded(&self) -> Result<DbTrackSections, bae_store::DbError> {
        let track = &self.sections_track_id;
        let unreadable = |reason: String| {
            bae_store::DbError::unreadable(format!("the place of track {track}"), reason)
        };
        let place = self
            .shown_place
            .as_ref()
            .ok_or_else(|| unreadable("the track has no place on its release".to_string()))?
            .track_place
            .clone();
        let narrowed = |value: i64| {
            u32::try_from(value).map_err(|_error| unreadable(format!("place value {value}")))
        };
        let position = super::release_tracks::track_position_of(
            &place.side_kind,
            narrowed(place.side_ordinal)?,
            narrowed(place.number)?,
        )
        .map_err(unreadable)?;
        Ok(DbTrackSections {
            track_id: self.sections_track_id.clone(),
            title: self.track_title.clone(),
            position_text: position.text(),
            works: super::details_rows::track_works_of_json(&self.work_rows.work_rows)?,
            credits: super::details_rows::details_credits_of_json(&self.credit_rows.credit_rows)?,
        })
    }
}
