//! What a release editor's form does to the release's CUE sheets, as
//! fragments over the release `release` and the form's edits `edits`, the
//! JSON object of a [`SheetEdits`](super::sheet_files::SheetEdits): which
//! audio file each sheet's `FILE` line then plays from, which tracks a save
//! deletes and adds, and how the release's files and tracks' audio are then
//! laid out. The editor's draft, its Files rows and the save read these, so
//! they never disagree.

// The audio files the edits pick for `FILE` lines, a line that plays no audio
// with a NULL `audio_file_id`.
coven::fragment!(
    PickedSheetLines(edits: String) {
        sheet_file_id: sql,
        file_reference: sql,
        audio_file_id: sql
    },
    r#"
    SELECT picked.value ->> 'sheet_file_id' AS sheet_file_id,
           picked.value ->> 'file_reference' AS file_reference,
           picked.value ->> 'audio_file_id' AS audio_file_id
    FROM json_each(json_extract(:edits, '$.picks')) AS picked
"#
);

// The sheets the edits ignore.
coven::fragment!(
    IgnoredSheets(edits: String) { sheet_file_id: sql },
    r#"
    SELECT ignored.value AS sheet_file_id
    FROM json_each(json_extract(:edits, '$.ignored')) AS ignored
"#
);

// Each track a CUE sheet carves, with the `FILE` line it is under and each file
// its body plays from now.
coven::fragment!(
    CarvedTrackFiles complete {
        release_id: sql,
        file_id: sql,
        file_reference: sql,
        sheet_file_id: sql
    },
    r#"
    SELECT cut.sheet_file_id, cut.file_reference, held.release_id, played.file_id
    FROM carved_tracks AS cut
    JOIN tracks AS held ON held.id = cut.track_id
    JOIN audio_formats AS format ON format.track_id = cut.track_id
    JOIN audio_format_segments AS played
      ON played.audio_format_id = format.id AND played.role = 'main'
"#
);

// Each `FILE` line of the release's sheets with the file its tracks' bodies
// play from now.
coven::fragment!(
    SheetLineFiles(release: String) { file_id: sql, file_reference: sql, sheet_file_id: sql },
    r#"
    SELECT DISTINCT line.sheet_file_id, line.file_reference, line.file_id
    FROM @crate::records::sheet_fragments::CarvedTrackFiles AS line
    WHERE line.release_id = :release
"#
);

// The lines the edits pick, outside the sheets they ignore, onto a file the
// lines do not play from now. The read starts from the picks, so edits that
// pick no file read none of the release's tracks, and the `+` keeps SQLite from
// passing every track of the release for each pick.
coven::fragment!(
    MovedSheetLines(release: String, edits: String) {
        to_file_id: sql,
        file_reference: sql,
        from_file_id: sql,
        sheet_file_id: sql
    },
    r#"
    WITH picks AS (
        SELECT picked.*
        FROM @crate::records::sheet_fragments::PickedSheetLines(edits: :edits) AS picked),
    skipped AS (
        SELECT ignored.*
        FROM @crate::records::sheet_fragments::IgnoredSheets(edits: :edits) AS ignored)
    SELECT DISTINCT lines.sheet_file_id, lines.file_reference, lines.file_id AS from_file_id,
           picks.audio_file_id AS to_file_id
    FROM picks
    CROSS JOIN @crate::records::sheet_fragments::CarvedTrackFiles AS lines
      ON lines.sheet_file_id = picks.sheet_file_id
     AND lines.file_reference = picks.file_reference
    WHERE +lines.release_id = :release
      AND picks.sheet_file_id NOT IN (SELECT sheet_file_id FROM skipped)
      AND picks.audio_file_id <> lines.file_id
"#
);

// Each track the save deletes, under an ignored sheet or a line that plays no
// audio, with its sheet and its place in the release's playing order. The read
// starts from the edits, so a form that edits no sheet reads none of the
// release's tracks.
coven::fragment!(
    DroppedSheetTracks complete(release: String, edits: String),
    r#"
    WITH silent (sheet_file_id, file_reference) AS (
        SELECT ignored.sheet_file_id, NULL
        FROM @crate::records::sheet_fragments::IgnoredSheets(edits: :edits) AS ignored
        UNION
        SELECT picked.sheet_file_id, picked.file_reference
        FROM @crate::records::sheet_fragments::PickedSheetLines(edits: :edits) AS picked
        WHERE picked.audio_file_id IS NULL)
    SELECT DISTINCT cut.track_id, cut.sheet_file_id, held.position
    FROM silent
    CROSS JOIN carved_tracks AS cut
      ON cut.sheet_file_id = silent.sheet_file_id
     AND cut.file_reference = COALESCE(silent.file_reference, cut.file_reference)
    CROSS JOIN tracks AS held ON held.id = cut.track_id
    WHERE held.release_id = :release
"#
);

// Each file that deleted tracks played and no track that stays plays once the
// picks are written, which the save adds a track for, with the sheet and the
// place in the release of the first deleted track that played it. It starts
// from the deleted tracks: SQLite otherwise reads every file that the library's
// tracks play, in the order of the GROUP BY.
coven::fragment!(
    SheetAddedFiles(release: String, edits: String) {
        sheet_file_id: sql,
        first_position: sql,
        file_id: sql
    },
    r#"
    WITH gone AS MATERIALIZED (
        SELECT dropped.*
        FROM @crate::records::sheet_fragments::DroppedSheetTracks(
            release: :release, edits: :edits) AS dropped),
    picks AS (
        SELECT picked.*
        FROM @crate::records::sheet_fragments::PickedSheetLines(edits: :edits) AS picked)
    SELECT played.file_id, gone.sheet_file_id, MIN(gone.position) AS first_position
    FROM gone
    CROSS JOIN audio_formats AS format ON format.track_id = gone.track_id
    CROSS JOIN audio_format_segments AS played
      ON played.audio_format_id = format.id AND played.role = 'main'
    WHERE NOT EXISTS (
        SELECT 1 FROM tracks AS stays
        JOIN audio_formats AS stays_format ON stays_format.track_id = stays.id
        JOIN audio_format_segments AS heard
          ON heard.audio_format_id = stays_format.id AND heard.role = 'main'
        LEFT JOIN carved_tracks AS cut ON cut.track_id = stays.id
        LEFT JOIN picks AS pick
               ON pick.sheet_file_id = cut.sheet_file_id
              AND pick.file_reference = cut.file_reference
        WHERE stays.release_id = :release
          AND stays.id NOT IN (SELECT track_id FROM gone)
          AND COALESCE(pick.audio_file_id, heard.file_id) = played.file_id)
    GROUP BY played.file_id
"#
);

// Each segment of the release's tracks on the file it then reads: a segment
// of a sheet's track on a moved line's file moves to the picked one, a pregap
// at the tail of that file among them. A deleted track has none, and a track
// the edits add has one, whole file, marked `added`, whose track id is its
// file's.
coven::fragment!(
    LaidSegments(release: String, edits: String) {
        track_id: sql,
        segment_index: sql,
        role: sql,
        file_id: sql,
        start_sample: sql,
        end_sample: sql,
        sample_rate: sql,
        moved: sql,
        added: sql
    },
    r#"
    WITH gone AS MATERIALIZED (
        SELECT dropped.track_id
        FROM @crate::records::sheet_fragments::DroppedSheetTracks(
            release: :release, edits: :edits) AS dropped),
    moved_files AS (
        SELECT moved.sheet_file_id, moved.from_file_id, MIN(moved.to_file_id) AS to_file_id
        FROM @crate::records::sheet_fragments::MovedSheetLines(
            release: :release, edits: :edits) AS moved
        GROUP BY moved.sheet_file_id, moved.from_file_id),
    fresh AS (
        SELECT added.*
        FROM @crate::records::sheet_fragments::SheetAddedFiles(
            release: :release, edits: :edits) AS added)
    SELECT format.track_id, played.segment_index, played.role,
           COALESCE(moved.to_file_id, played.file_id) AS file_id,
           played.start_sample, played.end_sample, format.sample_rate,
           moved.to_file_id IS NOT NULL AS moved, 0 AS added
    FROM audio_format_segments AS played
    JOIN audio_formats AS format ON format.id = played.audio_format_id
    JOIN tracks AS held ON held.id = format.track_id
    LEFT JOIN carved_tracks AS cut ON cut.track_id = format.track_id
    LEFT JOIN moved_files AS moved
           ON moved.sheet_file_id = cut.sheet_file_id AND moved.from_file_id = played.file_id
    WHERE held.release_id = :release
      AND held.id NOT IN (SELECT track_id FROM gone)
    UNION ALL
    SELECT file_id, 0, 'main', file_id, 0, NULL, 1, 0, 1
    FROM fresh
"#
);

// The release's files, with the columns of `release_files`, each picked file
// laid out as a CUE image, each file a track is added for laid out as a
// whole-file track and each file a line moved off that no segment then reads
// as one no track plays from. `segments` are the release's segments as the
// edits lay them out ([`LaidSegments`]).
coven::fragment!(
    LaidFiles(release: String, edits: String)
    with segments(file_id TEXT, added INTEGER) {
        source_audio_layout: sql,
        id: sql,
        release_id: sql,
        original_filename: sql,
        content_type: sql,
        created_at: sql,
        file: sql,
        role: sql,
        document_kind: sql,
        source_audio_content_type: sql,
        source_audio_container: sql,
        source_audio_duration_ms: sql,
        source_audio_sample_rate_hz: sql,
        source_audio_bits_per_sample: sql,
        source_audio_bitrate_kbps: sql,
        source_audio_channels: sql
    },
    r#"
    WITH moved AS MATERIALIZED (
        SELECT lines.from_file_id, lines.to_file_id
        FROM @crate::records::sheet_fragments::MovedSheetLines(
            release: :release, edits: :edits) AS lines)
    SELECT file.id, file.release_id, file.original_filename, file.content_type,
           file.created_at, file.file, file.role, file.document_kind,
           CASE WHEN file.id IN (SELECT added.file_id FROM segments AS added
                                 WHERE added.added) THEN 'file'
                WHEN file.id IN (SELECT to_file_id FROM moved) THEN 'cue'
                WHEN file.id IN (SELECT from_file_id FROM moved)
                     AND file.id NOT IN (SELECT heard.file_id FROM segments AS heard)
                     THEN NULL
                ELSE file.source_audio_layout END AS source_audio_layout,
           file.source_audio_content_type, file.source_audio_container,
           file.source_audio_duration_ms, file.source_audio_sample_rate_hz,
           file.source_audio_bits_per_sample, file.source_audio_bitrate_kbps,
           file.source_audio_channels
    FROM release_files AS file
    WHERE file.release_id = :release
"#
);

// Each `FILE` line of the release's sheets once the edits lay it out, over the
// release's files as the edits lay them out, `files` ([`LaidFiles`]): the file
// it plays from, NULL where it plays no audio, where the first track under it
// comes in the release, and the audio files it can play from as a JSON array in
// file name order, the one it plays from flagged. The stored tracks keep a line
// its options when the edits drop the tracks it carves.
coven::fragment!(
    LaidSheetLines(release: String, edits: String)
    with files(
        id TEXT, file TEXT, role TEXT, original_filename TEXT, source_audio_content_type TEXT,
        source_audio_layout TEXT, source_audio_duration_ms INTEGER
    ) {
        sheet_file_id: sql,
        file_reference: sql,
        file_id: sql,
        position: sql,
        options: sql
    },
    r#"
    WITH lines AS (
        SELECT stored.*
        FROM @crate::records::sheet_fragments::SheetLineFiles(release: :release) AS stored),
    picks AS (
        SELECT picked.*
        FROM @crate::records::sheet_fragments::PickedSheetLines(edits: :edits) AS picked),
    audio AS MATERIALIZED (
        SELECT files.* FROM files WHERE files.role = 'audio'),
    laid_lines AS MATERIALIZED (
        SELECT line.sheet_file_id, line.file_reference,
               CASE WHEN pick.sheet_file_id IS NULL THEN line.file_id
                    ELSE pick.audio_file_id END AS file_id,
               line.file_id AS stored_file_id
        FROM lines AS line
        LEFT JOIN picks AS pick
               ON pick.sheet_file_id = line.sheet_file_id
              AND pick.file_reference = line.file_reference),
    line_ends AS MATERIALIZED (
        SELECT cut.sheet_file_id, cut.file_reference,
               MAX(COALESCE(played.end_sample, played.start_sample) * 1000
                   / format.sample_rate) AS end_ms,
               MIN(held.position) AS position
        FROM carved_tracks AS cut
        JOIN tracks AS held ON held.id = cut.track_id
        JOIN audio_formats AS format ON format.track_id = cut.track_id
        JOIN audio_format_segments AS played
          ON played.audio_format_id = format.id AND played.role = 'main'
        WHERE held.release_id = :release
        GROUP BY cut.sheet_file_id, cut.file_reference),
    line_files AS (
        SELECT line.sheet_file_id, line.file_reference, line.file_id AS option_id
        FROM laid_lines AS line WHERE line.file_id IS NOT NULL
        UNION
        SELECT line.sheet_file_id, line.file_reference, line.stored_file_id
        FROM laid_lines AS line
        UNION
        SELECT line.sheet_file_id, line.file_reference, file.id
        FROM audio AS file
        CROSS JOIN coven_file_reads AS readable ON readable.file = file.file
        CROSS JOIN laid_lines AS line
        WHERE file.source_audio_layout IS NULL AND readable.source IS NOT NULL)
    SELECT line.sheet_file_id, line.file_reference, line.file_id, ends.position,
           json_group_array(json_object(
               'file_id', file.id, 'name', file.original_filename,
               'content_type', file.source_audio_content_type,
               'bound', json(CASE WHEN file.id = line.file_id THEN 'true' ELSE 'false' END),
               'fits', json(CASE WHEN ends.end_ms <= file.source_audio_duration_ms
                                 THEN 'true'
                                 WHEN ends.end_ms > file.source_audio_duration_ms
                                 THEN 'false' END))
               ORDER BY file.original_filename COLLATE natural_order, file.id) AS options
    FROM line_files AS option
    JOIN audio AS file ON file.id = option.option_id
    JOIN laid_lines AS line
      ON line.sheet_file_id = option.sheet_file_id
     AND line.file_reference = option.file_reference
    JOIN line_ends AS ends
      ON ends.sheet_file_id = option.sheet_file_id
     AND ends.file_reference = option.file_reference
    GROUP BY line.sheet_file_id, line.file_reference
"#
);

// Each sheet's caption over the sheets' lines `lines` ([`LaidSheetLines`]): its
// count of lines that play audio, those lines and the ones that play none
// (NULL when every line plays audio), each as a JSON array of
// `{file_reference, options}` in the order the sheet's tracks reach them.
coven::fragment!(
    SheetLineCaptions
    with lines(
        sheet_file_id TEXT, file_reference TEXT, file_id TEXT, position INTEGER, options TEXT
    ) {
        sheet_file_id: sql,
        bound_count: sql,
        bound: sql,
        unbound: sql
    },
    r#"
    SELECT listed.sheet_file_id, COUNT(listed.file_id) AS bound_count,
           json_group_array(json_object(
               'file_reference', listed.file_reference, 'options', json(listed.options))
               ORDER BY listed.position) FILTER (WHERE listed.file_id IS NOT NULL) AS bound,
           CASE WHEN COUNT(*) > COUNT(listed.file_id) THEN
               json_group_array(json_object(
                   'file_reference', listed.file_reference, 'options', json(listed.options))
                   ORDER BY listed.position) FILTER (WHERE listed.file_id IS NULL) END
               AS unbound
    FROM lines AS listed
    GROUP BY listed.sheet_file_id
"#
);
