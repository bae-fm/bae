//! The release editor's file lists: its Files read, over the release's files
//! as the edits its form makes to the CUE sheets lay them out, and its Images
//! read.

// The files the release editor's Files list shows, one row each with the JSON
// of the file and, for a sheet, of the sheet, as [`ListedReleaseFiles`] gives
// them, in the release's file order: the files no
// track plays from, and each CUE sheet none of whose tracks stay, as the form's
// edits `edits` (the JSON object of a
// [`SheetEdits`](super::sheet_files::SheetEdits)) lay the release's files out
// ([`LaidFiles`](super::sheet_fragments::LaidFiles)). A sheet is listed by its
// caption, with the side it was on if the form still places it. Its place
// choices are the sides of the mediums the form lays the release out on
// ([`BaseMediums`](super::layout_fragments::BaseMediums)).
coven::read!(
    EditorFileRows(release: String, applied: bool, mediums: String, edits: String) {
        file_json: String,
        sheet_without_tracks: Option<String>,
    },
    r#"
    WITH gone AS MATERIALIZED (
        SELECT dropped.*
        FROM @crate::records::sheet_fragments::DroppedSheetTracks(
            release: :release, edits: :edits) AS dropped),
    skipped AS (
        SELECT ignored.*
        FROM @crate::records::sheet_fragments::IgnoredSheets(edits: :edits) AS ignored),
    segments AS MATERIALIZED (
        SELECT segment.*
        FROM @crate::records::sheet_fragments::LaidSegments(
            release: :release, edits: :edits) AS segment),
    files AS MATERIALIZED (
        SELECT laid.*
        FROM @crate::records::sheet_fragments::LaidFiles(
            release: :release, edits: :edits,
            segments: (SELECT segment.file_id, segment.added FROM segments AS segment)) AS laid),
    sheet_lines AS MATERIALIZED (
        SELECT line.*
        FROM @crate::records::sheet_fragments::LaidSheetLines(
            release: :release, edits: :edits,
            files: (SELECT laid_file.id, laid_file.file, laid_file.role,
                           laid_file.original_filename, laid_file.source_audio_content_type,
                           laid_file.source_audio_layout, laid_file.source_audio_duration_ms
                    FROM files AS laid_file)) AS line),
    captions AS (
        SELECT caption.*
        FROM @crate::records::sheet_fragments::SheetLineCaptions(
            lines: (SELECT laid_line.sheet_file_id, laid_line.file_reference,
                           laid_line.file_id, laid_line.position, laid_line.options
                    FROM sheet_lines AS laid_line)) AS caption),
    starting AS (
        SELECT base.*
        FROM @crate::records::layout_fragments::BaseMediums(
            release: :release, applied: :applied, mediums: :mediums) AS base),
    choices AS (
        SELECT listed.*
        FROM @crate::records::place_fragments::SheetSideChoicesJson(
            mediums: (SELECT position, :release, position, carrier, sides FROM starting))
            AS listed),
    placed AS (
        SELECT place.*
        FROM @crate::records::place_fragments::TrackPlaces(
            mediums: (SELECT stored.*
                      FROM @crate::records::place_fragments::StoredMediums AS stored
                      WHERE stored.release_id = :release),
            places: (SELECT stored.*
                     FROM @crate::records::place_fragments::StoredPlaces AS stored
                     WHERE stored.release_id = :release)) AS place),
    sheeted AS (
        SELECT carried.*
        FROM @crate::records::place_fragments::PlacedWithSheetSides(
            placed: (SELECT track_id, position, medium_position, side, number, side_kind,
                            side_ordinal, stated_length_ms
                     FROM placed)) AS carried),
    first_places AS (
        SELECT DISTINCT sheet_file_id, sheet_medium, sheet_side, sheet_kind, sheet_ordinal
        FROM sheeted
        WHERE sheet_file_id IS NOT NULL),
    sheets AS (
        SELECT sheet.id AS file_id,
               json_object(
                   'file_id', first.sheet_file_id, 'name', sheet.original_filename,
                   'place', json(CASE WHEN skipped.sheet_file_id IS NULL THEN json_object(
                       'medium', first.sheet_medium, 'side', first.sheet_side,
                       'kind', first.sheet_kind, 'ordinal', first.sheet_ordinal) END),
                   'bound_count', caption.bound_count,
                   'bound', json(caption.bound), 'unbound', json(caption.unbound),
                   'side_choices', json((SELECT choices FROM choices))) AS sheet
        FROM release_files AS sheet
        JOIN captions AS caption ON caption.sheet_file_id = sheet.id
        LEFT JOIN skipped ON skipped.sheet_file_id = sheet.id
        JOIN first_places AS first ON first.sheet_file_id = sheet.id
        WHERE sheet.release_id = :release
          AND NOT EXISTS (SELECT 1 FROM carved_tracks AS cut
                          WHERE cut.sheet_file_id = sheet.id
                            AND cut.track_id NOT IN (SELECT track_id FROM gone)))
    SELECT entry.file_json, entry.sheet_without_tracks
    FROM @crate::records::file_fragments::ListedReleaseFiles(
        files: (SELECT * FROM files),
        segments: (SELECT file_id FROM segments),
        carved: (SELECT cut.sheet_file_id
                 FROM release_files AS carving
                 JOIN carved_tracks AS cut ON cut.sheet_file_id = carving.id
                 WHERE carving.release_id = :release
                   AND cut.track_id NOT IN (SELECT track_id FROM gone)),
        sheets: (SELECT file_id, sheet FROM sheets)) AS entry
    WHERE entry.in_files
    ORDER BY entry.listed_name COLLATE natural_order, entry.listed_file_id
"#
);

// The images the release editor's Images section shows, one row each as
// [`ListedReleaseFiles`]'s `file_json` holds them, in the release's file order:
// the release's files in a format the gallery shows
// ([`ShowableImageTypes`](super::file_fragments::ShowableImageTypes)).
coven::read!(
    EditorImageRows(release: String),
    r#"
    SELECT image.*
    FROM @crate::records::file_fragments::FileDocuments(
        files: (SELECT file.*
                FROM @crate::records::file_fragments::ReleaseFileColumns AS file
                WHERE file.release_id = :release
                  AND file.content_type IN (
                      SELECT shown.content_type
                      FROM @crate::records::file_fragments::ShowableImageTypes AS shown))) AS image
    ORDER BY image.original_filename COLLATE natural_order, image.document_file_id
"#
);
