//! A release's tracks as its detail groups them, with how long they play.

// No ratings: the `given` relation of a read that shows none, which gives
// each track the rating a row of *None* shows.
coven::fragment!(
    NoTrackRatings { track_id: sql, shown: sql },
    r#"
    SELECT track.id AS track_id, json_quote('Hidden') AS shown
    FROM tracks AS track
"#
);

// The release's tracks in playing order, grouped by side or disc (a run of
// tracks on one side is one group), as a JSON array of groups: each group
// with the heading and playing time it can show, where its second column
// starts, and its tracks with their credits and the rating `given` gives each.
// A track shows its own credits, else its album's, which the fragment reads
// once for the release.
coven::fragment!(
    TrackGroups on releases
    with given(track_id TEXT, shown TEXT) { track_groups: String },
    r#"
    WITH own_mediums AS (
        SELECT stored.*
        FROM @crate::records::place_fragments::StoredMediums AS stored
        WHERE stored.release_id = @parent.id),
    own_places AS (
        SELECT stored.*
        FROM @crate::records::place_fragments::StoredPlaces AS stored
        WHERE stored.release_id = @parent.id),
    placed AS (
        SELECT track.id, track.title, track.duration_ms, place.position, place.number,
               place.side_kind, place.side_ordinal,
               COALESCE(@crate::records::credit_fragments::TrackOwnCredits(parent: track), '[]')
                   AS own_credits,
               (SELECT seen.shown FROM given AS seen WHERE seen.track_id = track.id)
                   AS rating
        FROM @crate::records::place_fragments::TrackPlaces(
            mediums: (SELECT * FROM own_mediums),
            places: (SELECT * FROM own_places)) AS place
        CROSS JOIN tracks AS track ON track.id = place.track_id
        WHERE track.release_id = @parent.id),
    of_album AS MATERIALIZED (
        SELECT @crate::records::fragments::AlbumCredits(parent: album) AS credits
        FROM albums AS album
        WHERE album.id = @parent.album_id),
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
                   'own_credits', json(own_credits),
                   'shown_credits', json(CASE own_credits WHEN '[]' THEN of_album.credits
                                                          ELSE own_credits END),
                   'rating', json(rating)) ORDER BY position) AS tracks
        FROM island
        CROSS JOIN of_album
        GROUP BY side_kind, side_ordinal, island)
    SELECT json_group_array(json_object(
               'heading', CASE WHEN side_kind <> 'flat'
                               THEN json_object('kind', side_kind, 'ordinal', side_ordinal) END,
               'total_duration_ms', total_duration_ms,
               'displayed_duration_ms', CASE WHEN shows_time AND total_duration_ms > 0
                                             THEN total_duration_ms END,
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
