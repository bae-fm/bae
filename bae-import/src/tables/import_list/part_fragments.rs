//! What the candidate pane's draft reads share: the draft's mediums, its tracks
//! with the unit each plays, the CUE sheets that head them, the files no track
//! plays, and the tallies of the tracks. Each fragment reads the draft of the
//! one candidate its `keys` name.

// The mediums of the draft of the one candidate `keys` names, as the place
// fragments take them.
coven::fragment!(
    DraftedMediums with keys(candidate_key BLOB) {
        id: i64,
        release_id: String,
        position: i64,
        medium: Option<String>,
        side_count: i64
    },
    r#"
    SELECT drafted.position AS id, drafted.content_hash AS release_id, drafted.position,
           drafted.medium, drafted.side_count
    FROM keys
    JOIN @crate::tables::import_state::row_fragments::DraftMediumRows AS drafted
        ON drafted.candidate_key = keys.candidate_key
"#);

// The tracks of the draft of the one candidate `keys` names, a row for each in
// the draft's order: the track as the draft stores it, its place on its side,
// the CUE sheet that carves it, and the folder's audio unit it plays with that
// unit's file, length and stretch of audio. `row_listed_ms` is the length the
// track's source lists, set only where `bae_lengths_disagree` finds that it
// differs too much from the audio's own. A track whose draft names no unit of
// the folder has none of the unit's columns.
coven::fragment!(
    PaneTrackRows with keys(candidate_key BLOB) {
        row_key: crate::CandidateKey,
        row_position: i64,
        row_track_id: String,
        row_title: String,
        row_track: String,
        row_side_kind: Option<String>,
        row_side_ordinal: Option<i64>,
        row_number: Option<i64>,
        row_medium_position: Option<i64>,
        row_medium_side: Option<i64>,
        row_sheet_id: Option<String>,
        row_listed_ms: Option<i64>,
        row_unit_position: Option<i64>,
        row_unit_kind: Option<String>,
        row_unit_length_ms: Option<i64>,
        row_unit_file: Option<String>,
        row_unit_file_name: Option<String>,
        row_unit_path: Option<Vec<u8>>,
        row_start_sample: Option<i64>,
        row_end_sample: Option<i64>,
        row_cue_start_ms: Option<i64>
    },
    r#"
    WITH drafted_places AS (
        SELECT drafted.track_id, drafted.content_hash, drafted.medium, drafted.side,
            drafted.track_number, drafted.stated_length_ms, drafted.position
        FROM keys
        JOIN @crate::tables::import_state::row_fragments::DraftTrackRows AS drafted
            ON drafted.candidate_key = keys.candidate_key
    ), place AS (
        SELECT placed.*
        FROM @bae_records::records::place_fragments::TrackPlaces(
            mediums: (SELECT * FROM @crate::tables::import_list::part_fragments::DraftedMediums(
                keys: (SELECT * FROM keys))),
            places: (SELECT * FROM drafted_places)) AS placed)
    SELECT t.candidate_key AS row_key, t.position AS row_position, t.track_id AS row_track_id, t.title AS row_title,
           t.track_json AS row_track, p.side_kind AS row_side_kind,
           p.side_ordinal AS row_side_ordinal, p.number AS row_number,
           p.medium_position AS row_medium_position, p.side AS row_medium_side,
           u.sheet_id AS row_sheet_id,
           CASE WHEN t.stated_length_ms IS NOT NULL AND u.duration_ms IS NOT NULL
                     AND bae_lengths_disagree(u.duration_ms, t.stated_length_ms)
                THEN t.stated_length_ms END AS row_listed_ms,
           u.position AS row_unit_position, u.file_kind AS row_unit_kind,
           u.duration_ms AS row_unit_length_ms, u.file_id AS row_unit_file,
           a.file_name AS row_unit_file_name, a.absolute_path AS row_unit_path,
           u.start_sample AS row_start_sample, u.end_sample AS row_end_sample,
           ct.start_cue_frames * 1000 / 75 AS row_cue_start_ms
    FROM keys
    JOIN @crate::tables::import_state::row_fragments::DraftTrackRows AS t
        ON t.candidate_key = keys.candidate_key
    JOIN place AS p ON p.track_id = t.track_id AND p.release_id = t.content_hash
    LEFT JOIN @crate::tables::import_list::fragments::DraftUnits AS matched
        ON matched.candidate_key = t.candidate_key AND matched.draft_track_id = t.track_id
    LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateUnits AS u
        ON u.candidate_key = t.candidate_key AND u.position = matched.draft_unit_position
    LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateFiles AS a
        ON a.candidate_key = t.candidate_key AND a.relative_path = u.file_id AND a.role = 'audio'
    LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateCueTracks AS ct
        ON ct.candidate_key = t.candidate_key AND ct.sheet_relative_path = u.sheet_id
        AND ct.position = u.cue_track_position
"#);

// The CUE sheets of the one candidate `keys` names, a row for each: the sheet
// as the pane's caption states it (what it is bound to, the side the draft
// puts it on, the audio each of its `FILE` lines plays and can play, and the
// sides it can be put on) as one JSON object.
coven::fragment!(
    PaneSheets with keys(candidate_key BLOB) {
        sheet_key: crate::CandidateKey,
        sheet_path: String,
        sheet_json: String
    },
    r#"
    WITH f AS (
        SELECT listed.*
        FROM keys
        JOIN @crate::tables::folder_scans::row_fragments::CandidateFiles AS listed
            ON listed.candidate_key = keys.candidate_key
    ), audio_json(relative_path, json) AS (
        SELECT relative_path, json_object('file_id', relative_path, 'name', file_name)
        FROM f
        WHERE role = 'audio'
    ), rows AS (
        SELECT track.row_position AS position, track.row_sheet_id AS sheet_id,
               track.row_medium_position AS medium_position, track.row_medium_side AS medium_side
        FROM @crate::tables::import_list::part_fragments::PaneTrackRows(
            keys: (SELECT * FROM keys)) AS track
    ), refs(sheet, file_reference, seq) AS (
        SELECT referenced.sheet, referenced.file_reference, referenced.seq
        FROM @crate::tables::folder_scans::row_fragments::CandidateSheetReferences(
            keys: (SELECT * FROM keys)) AS referenced
    ), side_choice_rows AS (
        SELECT choice.*
        FROM @bae_records::records::place_fragments::SheetSideChoices(
            mediums: (SELECT * FROM @crate::tables::import_list::part_fragments::DraftedMediums(
                keys: (SELECT * FROM keys)))) AS choice
        ORDER BY choice.medium, choice.side
    ), side_choices AS (
        SELECT json_group_array(json_object('medium', c.medium, 'side', c.side, 'kind',
            c.kind, 'ordinal', c.ordinal) ORDER BY c.medium, c.side) AS json
        FROM side_choice_rows AS c
    ), reference_json(sheet, seq, bound, json) AS (
        SELECT r.sheet, r.seq, sa.audio_relative_path IS NOT NULL,
            json_object('file_reference', r.file_reference, 'file_id',
            sa.audio_relative_path, 'options', json((
                SELECT json_group_array(json_object('file_id', o.audio_relative_path, 'offer',
                    o.offer, 'codec', o.codec) ORDER BY fo.position)
                FROM @crate::tables::folder_scans::row_fragments::CandidateSheetOffers AS o
                JOIN f AS fo ON fo.relative_path = o.audio_relative_path
                WHERE o.candidate_key = (SELECT candidate_key FROM keys)
                    AND o.sheet_relative_path = r.sheet AND o.file_reference = r.file_reference
            )))
        FROM refs AS r
        LEFT JOIN @crate::tables::folder_scans::row_fragments::CandidateSheetAudio AS sa
            ON sa.candidate_key = (SELECT candidate_key FROM keys)
            AND sa.sheet_relative_path = r.sheet AND sa.file_reference = r.file_reference
    ), sheet_audio_counts(sheet, count) AS (
        SELECT sheet_relative_path, COUNT(*)
        FROM @crate::tables::folder_scans::row_fragments::CandidateSheetAudio AS counted
        WHERE counted.candidate_key = (SELECT candidate_key FROM keys)
        GROUP BY sheet_relative_path
    )
    SELECT s.candidate_key AS sheet_key, s.relative_path AS sheet_path,
        json_object('sheet_id', s.relative_path, 'name',
            s.relative_path, 'bound', CASE s.sheet_binding WHEN 'resolved' THEN CASE
            COALESCE(n.count, 0) WHEN 0 THEN json_object('binding', 'resolved_to_none')
            WHEN 1 THEN json_object('binding', 'describes', 'audio', json((
                SELECT a.json
                FROM @crate::tables::folder_scans::row_fragments::CandidateSheetAudio AS sa
                JOIN audio_json AS a ON a.relative_path = sa.audio_relative_path
                WHERE sa.candidate_key = s.candidate_key
                    AND sa.sheet_relative_path = s.relative_path
            ))) ELSE json_object('binding', 'describes_files', 'audio_count', n.count) END
            WHEN 'unresolved' THEN json_object('binding', 'unresolved', 'requested',
            json((
                SELECT json_group_array(r.file_reference ORDER BY r.seq)
                FROM refs AS r
                WHERE r.sheet = s.relative_path AND NOT EXISTS (
                    SELECT 1
                    FROM @crate::tables::folder_scans::row_fragments::CandidateSheetAudio AS sa
                    WHERE sa.candidate_key = s.candidate_key
                        AND sa.sheet_relative_path = s.relative_path
                        AND sa.file_reference = r.file_reference)
            ))) WHEN 'refused_codec' THEN json_object('binding', 'refused_codec', 'codec',
            s.sheet_binding_codec) ELSE json_object('binding', s.sheet_binding) END,
            'place', s.sheet_place, 'assigned', json((
                SELECT json_object('medium', c.medium, 'side', c.side, 'kind', c.kind,
                    'ordinal', c.ordinal)
                FROM (
                    SELECT medium_position, medium_side
                    FROM rows
                    WHERE rows.sheet_id = s.relative_path
                    ORDER BY position
                    LIMIT 1
                ) AS first_track
                JOIN side_choice_rows AS c ON c.medium = first_track.medium_position
                    AND c.side = CASE WHEN c.kind = 'sided' THEN first_track.medium_side
                                      ELSE 1 END
            )), 'bound_audio', json((
                SELECT CASE COUNT(*) WHEN 0 THEN json_object('kind', 'none') WHEN 1 THEN
                    json_object('kind', 'one', 'reference', json(MIN(r.json))) ELSE
                    json_object('kind', 'several', 'references', json_group_array(json(r.json)
                    ORDER BY r.seq)) END
                FROM reference_json AS r
                WHERE r.sheet = s.relative_path AND r.bound
            )), 'unbound_references', CASE WHEN EXISTS (
                SELECT 1
                FROM reference_json AS r
                WHERE r.sheet = s.relative_path AND NOT r.bound
            ) THEN json((
                SELECT json_group_array(json(r.json) ORDER BY r.seq)
                FROM reference_json AS r
                WHERE r.sheet = s.relative_path AND NOT r.bound
            )) END, 'side_choices', CASE WHEN s.sheet_binding = 'resolved' THEN json((
                SELECT json
                FROM side_choices
            )) ELSE json('[]') END) AS sheet_json
    FROM f AS s
    LEFT JOIN sheet_audio_counts AS n ON n.sheet = s.relative_path
    WHERE s.role = 'track_sheet'
"#);

// The files of the one candidate `keys` names that no track of its draft plays
// from, a row for each: its audio files that no unit offers, its images the
// picker cannot show, its documents and other files, and each CUE sheet that
// carves no track of the draft, with the sheet's caption as a JSON object.
coven::fragment!(
    PaneFileRows with keys(candidate_key BLOB) {
        unplayed_key: crate::CandidateKey,
        unplayed_position: i64,
        unplayed_file: String,
        unplayed_size: i64,
        unplayed_role: String,
        unplayed_sheet: Option<String>
    },
    r#"
    SELECT f.candidate_key AS unplayed_key, f.position AS unplayed_position,
           f.relative_path AS unplayed_file, f.size AS unplayed_size, f.role AS unplayed_role,
           sheet.sheet_json AS unplayed_sheet
    FROM keys
    JOIN @crate::tables::folder_scans::row_fragments::CandidateFiles AS f
        ON f.candidate_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_list::part_fragments::PaneSheets(
        keys: (SELECT * FROM keys)) AS sheet ON sheet.sheet_path = f.relative_path
    WHERE f.relative_path IN (
        SELECT free.file_id
        FROM @bae_records::records::file_fragments::UnplayedFiles(
            listed: (SELECT g.relative_path,
                         g.relative_path IN (
                             SELECT shown.relative_path
                             FROM @crate::tables::folder_scans::row_fragments::ShowableArtwork
                                 AS shown
                             WHERE shown.candidate_key = keys.candidate_key)
                     FROM @crate::tables::folder_scans::row_fragments::CandidateFiles AS g
                     WHERE g.candidate_key = keys.candidate_key),
            track_reads: (SELECT NULL, read.row_sheet_id
                          FROM @crate::tables::import_list::part_fragments::PaneTrackRows(
                              keys: (SELECT * FROM keys)) AS read
                          UNION ALL
                          SELECT offered.file_id, NULL
                          FROM @crate::tables::folder_scans::row_fragments::CandidateUnits
                              AS offered
                          WHERE offered.candidate_key = keys.candidate_key)) AS free)
"#);

// How many tracks the draft of the one candidate `keys` names holds, how many
// of them nobody has titled, and how long they play together, in
// milliseconds.
coven::fragment!(
    DraftTally with keys(candidate_key BLOB) {
        tally_key: crate::CandidateKey,
        tally_tracks: i64,
        tally_untitled: i64,
        tally_length_ms: i64
    },
    r#"
    SELECT keys.candidate_key AS tally_key, COUNT(track.row_key) AS tally_tracks,
           COUNT(track.row_key) FILTER (WHERE bae_trim(track.row_title) = '') AS tally_untitled,
           COALESCE(SUM(track.row_unit_length_ms), 0) AS tally_length_ms
    FROM keys
    LEFT JOIN @crate::tables::import_list::part_fragments::PaneTrackRows(
        keys: (SELECT * FROM keys)) AS track ON track.row_key = keys.candidate_key
    GROUP BY keys.candidate_key
"#);
