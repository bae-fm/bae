//! A release's tracks as its detail groups them, with how long they play and
//! whether any performs a work.

// No ratings: the `given` relation of a read that shows none, which gives
// each track the rating a row of *None* shows.
coven::fragment!(
    NoTrackRatings { track_id: String, shown: String },
    r#"
    SELECT track.id AS track_id, json_quote('Hidden') AS shown
    FROM tracks AS track
"#
);

// The release's tracks in playing order, grouped by side or disc (a run of
// tracks on one side is one group), as a JSON array of groups: each group
// with its tracks' lengths added up, whether the release has more than one
// group, where its second column starts, and its tracks with their credits,
// works and the rating `given` gives each.
coven::fragment!(
    TrackGroups on releases
    with given(track_id TEXT, shown TEXT) { track_groups: String },
    r#"
    WITH own_mediums AS (
        SELECT medium.id, medium.release_id, medium.position, medium.medium, medium.side_count
        FROM release_mediums AS medium
        WHERE medium.release_id = @parent.id),
    own_places AS (
        SELECT held.id, held.release_id, held.medium_id, held.side, held.track_number,
               held.stated_length_ms, held.position
        FROM tracks AS held
        WHERE held.release_id = @parent.id),
    placed AS (
        SELECT track.id, track.title, track.duration_ms, place.position, place.number,
               place.side_kind, place.side_ordinal,
               COALESCE(@crate::records::credit_fragments::TrackOwnCredits(parent: track), '[]')
                   AS own_credits,
               @crate::records::credit_fragments::TrackCredits(parent: track) AS shown_credits,
               (SELECT json_group_array(json_object(
                           'work_id', work.id, 'title', work.title, 'composer_names',
                           @crate::records::credit_fragments::WorkComposerNames(parent: work))
                           ORDER BY performed.position, performed.id)
                FROM track_works AS performed
                JOIN works AS work ON work.id = performed.work_id
                WHERE performed.track_id = track.id) AS works,
               (SELECT seen.shown FROM given AS seen WHERE seen.track_id = track.id)
                   AS rating
        FROM tracks AS track
        JOIN @crate::records::place_fragments::TrackPlaces(
            mediums: (SELECT * FROM own_mediums),
            places: (SELECT * FROM own_places)) AS place
          ON place.track_id = track.id
        WHERE track.release_id = @parent.id),
    island AS (
        SELECT placed.*,
               ROW_NUMBER() OVER (ORDER BY position)
               - ROW_NUMBER() OVER (PARTITION BY side_kind, side_ordinal ORDER BY position)
                   AS island
        FROM placed),
    grouped AS (
        SELECT side_kind, side_ordinal, MIN(position) AS first_position,
               SUM(duration_ms) AS total_duration_ms,
               COUNT(*) OVER () > 1 AS shows_time,
               CASE WHEN COUNT(*) > 8 THEN (COUNT(*) + 1) / 2 END AS second_column_start,
               json_group_array(json_object(
                   'id', id, 'title', title, 'duration_ms', duration_ms, 'number', number,
                   'own_credits', json(own_credits), 'shown_credits', json(shown_credits),
                   'works', json(works), 'rating', json(rating)) ORDER BY position) AS tracks
        FROM island
        GROUP BY side_kind, side_ordinal, island)
    SELECT json_group_array(json_object(
               'side_kind', side_kind, 'side_ordinal', side_ordinal,
               'total_duration_ms', total_duration_ms, 'shows_time', shows_time,
               'second_column_start', second_column_start,
               'tracks', json(tracks)) ORDER BY first_position) AS track_groups
    FROM grouped
"#
);

// How long the release's tracks play.
coven::fragment!(
    TotalDuration on releases { total_duration_ms: i64 },
    r#"
    SELECT COALESCE(SUM(held.duration_ms), 0) AS total_duration_ms
    FROM tracks AS held
    WHERE held.release_id = @parent.id
"#
);
