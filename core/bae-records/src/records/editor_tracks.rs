//! A release's tracks as the release editor reads their audio: as the library
//! holds them, which the editor opens on
//! ([`EditorRelease`](super::release_edit_rows::EditorRelease)), and as a
//! form's draft lays them out
//! ([`DraftEditorTrackRows`]).

use super::read::source_audio_layout_of;
use super::release_tracks::{track_position_of, track_side_of};
use super::*;
#[cfg(any(test, feature = "test-utils"))]
use bae_store::statement_rows;

// The rows of the release editor's tracks, over the release `release` and the
// edits `edits` its form makes to the CUE sheets, with the release's tracks at
// `places` on `mediums`: each track at a place, each track the edits add among
// them, and each side or disc of a medium no track sits on (`empty_side`).
//
// A row gives, for a track the edits add, the title the edits give it by its
// file's id (`added_title`). It gives its side's kind and ordinal and its number there, its stored
// track as a JSON object whose length is the one the edits lay out (a track on
// a line moved to another file plays to that file's end where it played to
// the end of the file before), the length its place lists for it where that
// disagrees with the track's own (`bae_lengths_disagree`), how many audio
// formats it stores and how many main segments they hold, and its first main
// segment as a JSON object: the file it names, where it starts in that file,
// and the name and audio layout of the release file of that id where the
// release holds one. A track a CUE sheet carves has the sheet as a JSON
// object: its name, the side its first track sits on, the choices of side, how
// many of its `FILE` lines play audio, the ones that play none, the line the
// track is under and the audio files that line can play from.
coven::fragment!(
    EditorTrackRows(release: String, edits: String)
    with mediums(
        id TEXT, release_id TEXT, position INTEGER, medium TEXT, side_count INTEGER
    ), places(
        id TEXT, release_id TEXT, medium_id TEXT, side INTEGER, track_number INTEGER,
        stated_length_ms INTEGER, position INTEGER
    ) {
        row_id: String,
        placed_medium: sql,
        placed_position: sql,
        empty_side: bool,
        side_kind: String,
        side_ordinal: i64,
        place_number: i64,
        listed_length_ms: Option<i64>,
        track: Option<String>,
        audio_format_count: i64,
        main_segment_count: i64,
        main_segment: Option<String>,
        is_added: bool,
        file_duration_ms: Option<i64>,
        added_title: Option<String>,
        sheet: Option<String>
    },
    r#"
    WITH placed AS MATERIALIZED (
        SELECT place.*
        FROM @crate::records::place_fragments::TrackPlaces(
            mediums: (SELECT * FROM mediums),
            places: (SELECT * FROM places)) AS place),
    sheeted AS (
        SELECT carried.*
        FROM @crate::records::place_fragments::PlacedWithSheetSides(
            placed: (SELECT placed.track_id, placed.position, placed.medium_position,
                            placed.side, placed.number, placed.side_kind, placed.side_ordinal,
                            placed.stated_length_ms
                     FROM placed)) AS carried),
    choices AS (
        SELECT choice.*
        FROM @crate::records::place_fragments::SheetSideChoices(
            mediums: (SELECT * FROM mediums)) AS choice),
    listed_choices AS (
        SELECT listed.*
        FROM @crate::records::place_fragments::SheetSideChoicesJson(
            mediums: (SELECT * FROM mediums)) AS listed),
    shown AS (
        SELECT sheeted.track_id AS row_id, sheeted.medium_position, sheeted.position,
               sheeted.number, sheeted.side_kind, sheeted.side_ordinal,
               sheeted.stated_length_ms, sheeted.sheet_medium, sheeted.sheet_side,
               sheeted.sheet_kind, sheeted.sheet_ordinal, 0 AS empty_side
        FROM sheeted
        UNION ALL
        SELECT 'empty:' || choices.medium || ':' || choices.side, choices.medium, choices.side,
               0, choices.kind, choices.ordinal, NULL, NULL, NULL, NULL, NULL, 1
        FROM choices
        WHERE choices.medium NOT IN (SELECT held.medium_position FROM placed AS held)),
    segments AS MATERIALIZED (
        SELECT segment.*
        FROM @crate::records::sheet_fragments::LaidSegments(
            release: :release, edits: :edits) AS segment),
    main AS MATERIALIZED (
        SELECT segments.track_id, MIN(segments.segment_index), segments.file_id,
               segments.start_sample * 1000 / segments.sample_rate AS start_ms,
               segments.end_sample IS NULL AND segments.moved AS to_new_end, segments.added,
               COUNT(*) AS main_count
        FROM segments WHERE segments.role = 'main'
        GROUP BY segments.track_id),
    files AS (
        SELECT laid_file.id, laid_file.file, laid_file.role, laid_file.original_filename,
               laid_file.source_audio_content_type, laid_file.source_audio_layout,
               laid_file.source_audio_duration_ms
        FROM @crate::records::sheet_fragments::LaidFiles(
            release: :release, edits: :edits,
            segments: (SELECT segment.file_id, segment.added FROM segments AS segment)) AS laid_file),
    sheet_lines AS MATERIALIZED (
        SELECT line.*
        FROM @crate::records::sheet_fragments::LaidSheetLines(
            release: :release, edits: :edits,
            files: (SELECT laid_file.id, laid_file.file, laid_file.role,
                           laid_file.original_filename, laid_file.source_audio_content_type,
                           laid_file.source_audio_layout, laid_file.source_audio_duration_ms
                    FROM files AS laid_file)) AS line),
    captions AS MATERIALIZED (
        SELECT caption.*
        FROM @crate::records::sheet_fragments::SheetLineCaptions(
            lines: (SELECT laid_line.sheet_file_id, laid_line.file_reference,
                           laid_line.file_id, laid_line.position, laid_line.options
                    FROM sheet_lines AS laid_line)) AS caption),
    laid AS (
        SELECT shown.*, held.id AS held_id, held.release_id, held.title, held.medium_id,
               held.side, held.track_number, held.stated_length_ms AS held_stated_length_ms,
               held.created_at,
               CASE WHEN main.to_new_end
                    THEN file.source_audio_duration_ms - main.start_ms
                    ELSE held.duration_ms END AS laid_duration_ms,
               COALESCE(main.main_count, 0) AS main_count, main.file_id AS main_file_id,
               main.start_ms AS main_start_ms, COALESCE(main.added, 0) AS is_added,
               file.id AS found_file_id, file.original_filename AS main_file_name,
               file.source_audio_layout AS main_file_layout,
               file.source_audio_duration_ms AS file_duration_ms,
               cut.sheet_file_id, cut.file_reference, line.options AS audio_options,
               caption.bound_count, caption.unbound
        FROM shown
        LEFT JOIN tracks AS held ON held.id = shown.row_id
        LEFT JOIN main ON main.track_id = shown.row_id
        LEFT JOIN files AS file ON file.id = main.file_id
        LEFT JOIN carved_tracks AS cut ON cut.track_id = shown.row_id
        LEFT JOIN sheet_lines AS line
               ON line.sheet_file_id = cut.sheet_file_id
              AND line.file_reference = cut.file_reference AND line.file_id IS NOT NULL
        LEFT JOIN captions AS caption ON caption.sheet_file_id = cut.sheet_file_id)
    SELECT laid.row_id, laid.medium_position AS placed_medium,
           laid.position AS placed_position, laid.empty_side, laid.side_kind,
           laid.side_ordinal, laid.number AS place_number,
           CASE WHEN laid.stated_length_ms IS NOT NULL
                     AND bae_lengths_disagree(laid.laid_duration_ms, laid.stated_length_ms)
                THEN laid.stated_length_ms END AS listed_length_ms,
           CASE WHEN laid.held_id IS NOT NULL THEN json_object(
               'id', laid.held_id, 'release_id', laid.release_id, 'title', laid.title,
               'medium_id', laid.medium_id, 'side', laid.side,
               'track_number', laid.track_number, 'duration_ms', laid.laid_duration_ms,
               'stated_length_ms', laid.held_stated_length_ms,
               'created_at', laid.created_at) END AS track,
           (SELECT COUNT(*) FROM audio_formats AS stored WHERE stored.track_id = laid.row_id)
               AS audio_format_count,
           laid.main_count AS main_segment_count,
           CASE WHEN laid.main_file_id IS NOT NULL THEN json_object(
               'file_id', laid.main_file_id, 'start_ms', laid.main_start_ms,
               'found', json(CASE WHEN laid.found_file_id IS NOT NULL THEN 'true'
                                  ELSE 'false' END),
               'name', laid.main_file_name, 'layout', laid.main_file_layout) END
               AS main_segment,
           laid.is_added, laid.file_duration_ms,
           (SELECT typed.value FROM json_each(json_extract(:edits, '$.titles')) AS typed
            WHERE typed.key = laid.row_id) AS added_title,
           (SELECT json_object(
                    'file_id', laid.sheet_file_id, 'name', sheet_file.original_filename,
                    'place', json_object(
                        'medium', laid.sheet_medium, 'side', laid.sheet_side,
                        'kind', laid.sheet_kind, 'ordinal', laid.sheet_ordinal),
                    'side_choices', json((SELECT listed_choices.choices FROM listed_choices)),
                    'line_count', laid.bound_count,
                    'file_reference', laid.file_reference,
                    'unbound_lines', json(laid.unbound),
                    'audio_options', json(laid.audio_options))
            FROM release_files AS sheet_file
            WHERE sheet_file.id = laid.sheet_file_id) AS sheet
    FROM laid
"#
);

// The rows of the editor's tracks ([`EditorTrackRows`]) as a release
// editor's form lays them out
// ([`ReleaseLaidPlaces`](super::layout_fragments::ReleaseLaidPlaces)), on the
// mediums the layout starts from
// ([`BaseMediums`](super::layout_fragments::BaseMediums)), which number the
// track table's headings and the choices of a CUE sheet's side.
coven::fragment!(
    DraftEditorTrackRows complete(
        release: String,
        applied: bool,
        mediums: String,
        places: String,
        moves: String,
        edits: String,
    ),
    r#"
    WITH starting AS (
        SELECT base.*
        FROM @crate::records::layout_fragments::BaseMediums(
            release: :release, applied: :applied, mediums: :mediums) AS base),
    laid AS (
        SELECT place.*
        FROM @crate::records::layout_fragments::ReleaseLaidPlaces(
            release: :release, applied: :applied, mediums: :mediums, places: :places,
            moves: :moves, edits: :edits) AS place)
    SELECT shown.*
    FROM @crate::records::editor_tracks::EditorTrackRows(
        release: :release, edits: :edits,
        mediums: (SELECT position, :release, position, carrier, sides FROM starting),
        places: (SELECT track_id, :release, medium, side, number, stated_length_ms, position
                 FROM laid)) AS shown
"#
);

// [`DraftEditorTrackRows`] in release order, for the tests of the layout and
// of the sheet edits.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    DraftEditorTracks(
        release: String,
        applied: bool,
        mediums: String,
        places: String,
        moves: String,
        edits: String,
    ),
    r#"
    SELECT draft.*
    FROM @crate::records::editor_tracks::DraftEditorTrackRows(
        release: :release, applied: :applied, mediums: :mediums, places: :places,
        moves: :moves, edits: :edits) AS draft
    ORDER BY draft.placed_medium, draft.placed_position
"#
);

/// A row's stored track, as [`EditorTrackRows`] writes it.
#[derive(serde::Deserialize)]
struct TrackColumns {
    id: String,
    release_id: String,
    title: String,
    medium_id: String,
    side: i64,
    track_number: i64,
    duration_ms: i64,
    stated_length_ms: Option<i64>,
    created_at: String,
}

/// The track of `columns`, or why they are no track.
fn track_of_columns(columns: TrackColumns) -> Result<DbTrack, String> {
    let id = columns.id;
    let broken = |column: &str, value: i64| format!("track {id} has {column} {value}");
    Ok(DbTrack {
        side: u8::try_from(columns.side)
            .ok()
            .and_then(std::num::NonZeroU8::new)
            .ok_or_else(|| broken("side", columns.side))?,
        track_number: u32::try_from(columns.track_number)
            .ok()
            .and_then(std::num::NonZeroU32::new)
            .ok_or_else(|| broken("track_number", columns.track_number))?,
        duration_ms: u64::try_from(columns.duration_ms)
            .map_err(|_error| broken("duration_ms", columns.duration_ms))?,
        stated_length_ms: columns
            .stated_length_ms
            .map(|length| {
                u64::try_from(length).map_err(|_error| broken("stated_length_ms", length))
            })
            .transpose()?,
        created_at: bae_util::timestamp::parse_rfc3339(&columns.created_at)
            .map_err(|error| format!("track {id} has an unreadable created_at: {error}"))?,
        release_id: columns.release_id,
        title: columns.title,
        medium_id: columns.medium_id,
        id,
    })
}

/// The first main segment of a row, as [`EditorTrackRows`] writes it.
#[derive(serde::Deserialize)]
struct SegmentJson {
    file_id: String,
    start_ms: u64,
    found: bool,
    name: Option<String>,
    layout: Option<String>,
}

/// The CUE sheet of a row, as [`EditorTrackRows`] writes it.
#[derive(serde::Deserialize)]
struct SheetJson {
    file_id: String,
    name: String,
    place: crate::DbSheetSideColumns,
    side_choices: Vec<crate::DbSheetSideColumns>,
    line_count: u32,
    file_reference: String,
    unbound_lines: Option<Vec<crate::records::sheet_files::DbSheetLine>>,
    audio_options: Vec<DbSheetAudioOption>,
}

/// The document `json` that holds `what` of the row `row_id`.
fn document<T: serde::de::DeserializeOwned>(
    json: &str,
    what: &str,
    row_id: &str,
) -> Result<T, DbError> {
    serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(format!("the {what} of {row_id}"), json, error))
}

/// A row of the editor's tracks that is a track the library holds, with the
/// columns of [`EditorTrackRows`] such a row has.
#[derive(serde::Deserialize)]
pub(super) struct StoredEditorTrack {
    row_id: String,
    side_kind: String,
    side_ordinal: i64,
    place_number: i64,
    listed_length_ms: Option<i64>,
    track: Option<String>,
    audio_format_count: i64,
    main_segment_count: i64,
    main_segment: Option<String>,
    sheet: Option<String>,
}

/// `value` of the row `row_id` in the integer type its column takes.
fn narrowed<T: TryFrom<i64>>(value: i64, row_id: &str) -> Result<T, DbError> {
    T::try_from(value).map_err(|_error| unreadable_row(row_id, format!("{value} is out of range")))
}

fn unreadable_row(row_id: &str, reason: String) -> DbError {
    DbError::unreadable(format!("the release editor's row {row_id}"), reason)
}

/// Where the row `row_id` places its track.
fn row_position(
    row_id: &str,
    side_kind: &str,
    side_ordinal: i64,
    place_number: i64,
) -> Result<bae_types::mediums::TrackPosition, DbError> {
    track_position_of(side_kind, narrowed(side_ordinal, row_id)?, narrowed(place_number, row_id)?)
        .map_err(|reason| unreadable_row(row_id, reason))
}

/// The first main segment of the row `row_id`, as its column `json` writes
/// it.
fn row_segment(row_id: &str, json: Option<&str>) -> Result<Option<SegmentJson>, DbError> {
    json.map(|json| document(json, "segment", row_id)).transpose()
}

impl StoredEditorTrack {
    /// The track the row is.
    pub(super) fn decoded(self) -> Result<DbReleaseEditTrack, DbError> {
        let row_id = self.row_id;
        let unreadable = |reason: String| unreadable_row(&row_id, reason);
        let position =
            row_position(&row_id, &self.side_kind, self.side_ordinal, self.place_number)?;
        let main_segment = row_segment(&row_id, self.main_segment.as_deref())?
            .map(|segment| {
                let file = match (segment.found, segment.name) {
                    (true, Some(name)) => Some(DbReleaseEditSourceFile {
                        name,
                        layout: segment
                            .layout
                            .as_deref()
                            .map(source_audio_layout_of)
                            .transpose()
                            .map_err(unreadable)?,
                    }),
                    (false, _) => None,
                    (true, None) => {
                        return Err(unreadable(format!(
                            "release file {} has no name",
                            segment.file_id
                        )))
                    }
                };
                Ok(DbReleaseEditSegment {
                    file_id: segment.file_id,
                    start_ms: segment.start_ms,
                    file,
                })
            })
            .transpose()?;
        let sheet = self
            .sheet
            .as_deref()
            .map(|json| {
                let sheet: SheetJson = document(json, "CUE sheet", &row_id)?;
                Ok::<_, DbError>(DbReleaseEditSheet {
                    file_id: sheet.file_id,
                    name: sheet.name,
                    place: sheet.place.decoded().map_err(unreadable)?,
                    side_choices: crate::DbSheetSideColumns::decoded_list(sheet.side_choices)
                        .map_err(unreadable)?,
                    line_count: sheet.line_count,
                    file_reference: sheet.file_reference,
                    unbound_lines: sheet.unbound_lines,
                    audio_options: sheet.audio_options,
                })
            })
            .transpose()?;
        let track =
            self.track.ok_or_else(|| unreadable("the library holds no such track".to_string()))?;
        let track: TrackColumns = document(&track, "track", &row_id)?;
        Ok(DbReleaseEditTrack {
            track: track_of_columns(track).map_err(unreadable)?,
            position,
            listed_length_ms: self
                .listed_length_ms
                .map(|length| narrowed(length, &row_id))
                .transpose()?,
            audio_format_count: self.audio_format_count,
            main_segment_count: self.main_segment_count,
            main_segment,
            sheet,
        })
    }
}

/// One row of the editor's tracks: a track the library holds, the track a
/// save adds for an audio file, or a side no track sits on.
fn row_of(row: EditorTrackRows) -> Result<DbReleaseEditRow, DbError> {
    let row_id = row.row_id;
    if row.empty_side {
        return track_side_of(&row.side_kind, narrowed(row.side_ordinal, &row_id)?)
            .map(DbReleaseEditRow::EmptySide)
            .map_err(|reason| unreadable_row(&row_id, reason));
    }
    if row.is_added {
        let unreadable = |reason: &str| unreadable_row(&row_id, reason.to_string());
        let name = row_segment(&row_id, row.main_segment.as_deref())?
            .and_then(|segment| segment.name)
            .ok_or_else(|| unreadable("an added track's file has no name"))?;
        let duration_ms = row
            .file_duration_ms
            .ok_or_else(|| unreadable("an added track's file has no length"))?;
        return Ok(DbReleaseEditRow::Added(DbReleaseEditAdded {
            duration_ms: narrowed(duration_ms, &row_id)?,
            position: row_position(&row_id, &row.side_kind, row.side_ordinal, row.place_number)?,
            file: super::sheet_files::AddedFile {
                typed_title: row.added_title,
                file_id: row_id,
                name,
            },
        }));
    }
    let stored = StoredEditorTrack {
        row_id,
        side_kind: row.side_kind,
        side_ordinal: row.side_ordinal,
        place_number: row.place_number,
        listed_length_ms: row.listed_length_ms,
        track: row.track,
        audio_format_count: row.audio_format_count,
        main_segment_count: row.main_segment_count,
        main_segment: row.main_segment,
        sheet: row.sheet,
    };
    Ok(DbReleaseEditRow::Stored(Box::new(stored.decoded()?)))
}

/// One row of a form's draft tracks ([`DraftEditorTrackRows`]): a track the
/// library holds, the track a save adds for an audio file, or a side no track
/// sits on.
pub fn draft_release_edit_row_of(row: DraftEditorTrackRows) -> Result<DbReleaseEditRow, DbError> {
    row_of(row.shown)
}

/// The rows of the release editor's tracks as `layout` lays them out, in
/// release order.
#[cfg(any(test, feature = "test-utils"))]
pub fn draft_release_edit_tracks_on(
    sql: &impl bae_store::ReadStatements,
    layout: &super::layout::LibraryLayout,
) -> Result<Vec<DbReleaseEditRow>, DbError> {
    let (applied, mediums, places) = layout.basis.clone().into_bindings();
    let params = DraftEditorTracksParams {
        release: layout.release_id.clone(),
        applied,
        mediums,
        places,
        moves: layout.moves.clone(),
        edits: layout.edits.clone(),
    };
    statement_rows(sql, &params)?
        .into_iter()
        .map(|row| draft_release_edit_row_of(row.draft))
        .collect()
}
