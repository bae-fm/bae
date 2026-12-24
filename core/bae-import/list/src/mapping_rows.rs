//! The pane's mapping table, read from the rows of the draft's parts.
//!
//! The scan stores the folder's audio layout with its files (the units in play
//! order, each one's length and preview range, and what each track sheet's
//! `FILE` lines can be bound to), and the draft stores each track's place. The
//! track table's read returns a row per draft track, joined to its audio unit
//! and marked by whether the preview player plays it. The files read returns a
//! row per file no track plays, and the images and left-out reads a row per
//! image and per file. The code here turns those rows into the mapping
//! table's types, grouping the track rows into sides and runs, and refuses a
//! draft whose tracks are not units of the folder in its order.

use super::pane_read::{
    DraftLeftOutFiles, PaneImagesParams, PaneImagesRow, PaneSummaryParams, PaneTracksParams,
    PaneTracksRow, PaneUnplayedFilesParams, PaneUnplayedFilesRow,
};
use super::*;
use bae_import_base::folder_scanner::{SheetBindingOffer, SheetReferenceOptions};
use bae_import_base::mapping::{
    MappingFile, MappingFileRow, MappingImage, MappingRole, MappingTable,
};
use bae_import_base::ImportError;
use bae_import_base::MappingContainer;
use bae_import_base::SheetBound;
use bae_import_base::SheetGroup;
use bae_import_base::SheetLines;
use bae_import_base::TrackAudition;
use bae_import_base::TrackSource;
use bae_import_base::TrackTableRow;
use bae_import_base::TrackTableRun;
use bae_import_base::TrackTableSide;

#[derive(serde::Deserialize)]
struct AudioJson {
    file_id: String,
    name: String,
}

#[derive(serde::Deserialize)]
struct ReferenceJson {
    file_reference: String,
    file_id: Option<String>,
    options: Vec<OptionJson>,
}

/// Some of a sheet's FILE lines, tagged by how many there are.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum LinesJson {
    None,
    One { reference: ReferenceJson },
    Several { references: Vec<ReferenceJson> },
}

#[derive(serde::Deserialize)]
struct OptionJson {
    file_id: String,
    offer: String,
    codec: Option<String>,
}

#[derive(serde::Deserialize)]
struct SheetJson {
    sheet_id: String,
    name: String,
    bound: BoundJson,
    place: String,
    assigned: Option<bae_records::DbSheetSideColumns>,
    bound_audio: LinesJson,
    unbound_references: LinesJson,
    side_choices: Vec<bae_records::DbSheetSideColumns>,
}

/// What a track sheet is bound to, tagged by the binding the statement
/// reads from the scan and from how many audio files the sheet is bound to.
#[derive(serde::Deserialize)]
#[serde(tag = "binding", rename_all = "snake_case")]
enum BoundJson {
    /// Resolved, and bound to no audio file, which [`sheet_group`] refuses.
    ResolvedToNone,
    /// Resolved, and bound to this one audio file.
    Describes {
        audio: AudioJson,
    },
    /// Resolved, and bound to this many audio files.
    DescribesFiles {
        audio_count: u32,
    },
    /// Bound to none, with no `FILE` line that asks for one.
    DescribesNothing,
    /// Bound to none, with the files its `FILE` lines ask for and the
    /// folder lacks.
    Unresolved {
        requested: Vec<String>,
    },
    RefusedTiming,
    RefusedCodec {
        codec: String,
    },
}

fn carried_role(role: &str) -> Result<MappingRole, ImportError> {
    match role {
        "audio" => Ok(MappingRole::Audio),
        "artwork" => Ok(MappingRole::Image),
        "document" => Ok(MappingRole::Document),
        "damaged_image" => Ok(MappingRole::DamagedImage),
        "other" => Ok(MappingRole::Other),
        other => Err(ImportError::Internal {
            detail: format!(
                "the statement returned an unknown role {other} for a file no track plays from"
            ),
        }),
    }
}

fn container(audio: &AudioJson) -> MappingContainer {
    MappingContainer { file_id: audio.file_id.clone(), name: audio.name.clone() }
}

fn sheet_group(sheet: SheetJson) -> Result<SheetGroup, ImportError> {
    let internal = |detail: String| ImportError::Internal { detail };
    let bound = match sheet.bound {
        BoundJson::Describes { audio } => SheetBound::Describes(container(&audio)),
        BoundJson::DescribesFiles { audio_count } => {
            SheetBound::DescribesFiles { audio_file_count: audio_count }
        }
        BoundJson::ResolvedToNone => {
            return Err(internal(format!("{} is bound to no audio", sheet.sheet_id)))
        }
        BoundJson::DescribesNothing => SheetBound::DescribesNothing,
        BoundJson::Unresolved { requested } => SheetBound::Unresolved { requested },
        BoundJson::RefusedTiming => SheetBound::RefusedTiming,
        BoundJson::RefusedCodec { codec } => SheetBound::RefusedCodec { codec },
    };
    let assigned = match (sheet.place.as_str(), sheet.assigned) {
        // A sheet on a side whose tracks the draft leaves out is on none of
        // the draft's.
        ("side", choice) => choice.map(|choice| choice.decoded().map_err(internal)).transpose()?,
        ("ignored", None) => None,
        (place, assigned) => {
            return Err(internal(format!(
                "track sheet {} is {place} with the choice {}",
                sheet.sheet_id,
                if assigned.is_some() { "of a side" } else { "of none" },
            )))
        }
    };
    let side_choices = sheet
        .side_choices
        .into_iter()
        .map(|choice| choice.decoded().map_err(internal))
        .collect::<Result<_, _>>()?;
    let bound_audio = sheet_lines(sheet.bound_audio)?;
    let unbound_references = sheet_lines(sheet.unbound_references)?;
    Ok(SheetGroup {
        sheet_id: sheet.sheet_id,
        name: sheet.name,
        bound,
        bound_audio,
        unbound_references,
        assigned,
        side_choices,
    })
}

fn sheet_lines(lines: LinesJson) -> Result<SheetLines, ImportError> {
    Ok(match lines {
        LinesJson::None => SheetLines::None,
        LinesJson::One { reference } => SheetLines::One(reference_options(reference)?),
        LinesJson::Several { references } => SheetLines::Several(
            references.into_iter().map(reference_options).collect::<Result<_, _>>()?,
        ),
    })
}

/// One FILE line of a sheet, with the audio it plays and the choices the
/// caption offers for it.
fn reference_options(reference: ReferenceJson) -> Result<SheetReferenceOptions, ImportError> {
    Ok(SheetReferenceOptions {
        file_reference: reference.file_reference,
        // A folder's audio is named by its relative path, its id.
        bound: reference.file_id.map(|file_id| MappingContainer { name: file_id.clone(), file_id }),
        options: reference
            .options
            .into_iter()
            .map(|option| {
                Ok(bae_import_base::folder_scanner::SheetBindingOption {
                    name: option.file_id.clone(),
                    file_id: option.file_id,
                    offer: match (option.offer.as_str(), option.codec) {
                        ("offered", None) => SheetBindingOffer::Offered,
                        ("refused_timing", None) => SheetBindingOffer::RefusedTiming,
                        ("refused_codec", Some(codec)) => SheetBindingOffer::RefusedCodec { codec },
                        ("refused_unreadable", None) => SheetBindingOffer::RefusedUnreadable,
                        (other, _) => {
                            return Err(ImportError::Internal {
                                detail: format!(
                                    "the statement returned an unknown sheet offer {other}"
                                ),
                            })
                        }
                    },
                })
            })
            .collect::<Result<Vec<_>, ImportError>>()?,
    })
}

fn internal(detail: String) -> ImportError {
    ImportError::Internal { detail }
}

fn sheet_of_json(json: &str) -> Result<SheetGroup, ImportError> {
    let sheet: SheetJson = serde_json::from_str(json)
        .map_err(|error| internal(format!("the pane's sheet caption: {error}")))?;
    sheet_group(sheet)
}

fn non_negative<T: TryFrom<i64>>(value: i64, what: &str) -> Result<T, ImportError>
where
    T::Error: std::fmt::Display,
{
    T::try_from(value).map_err(|error| internal(format!("{what} is {value}: {error}")))
}

/// The track table's rows as the sides and runs they sit on: a side for each
/// stretch of rows on one side, and on it a run for each stretch of rows that
/// one CUE sheet carves, under the sheet's caption; every other row is a run
/// of its own. `None` when the draft has no track. Refuses a draft whose
/// tracks are not units of the folder's audio in its order: every write that
/// changes the folder's files rebuilds the draft, so a mismatch is a stored
/// state that contradicts itself.
pub fn track_sides_of(
    rows: Vec<PaneTracksRow>,
) -> Result<Option<Vec<TrackTableSide>>, ImportError> {
    let mut sides: Vec<(String, u32, TrackTableSide)> = Vec::new();
    let mut previous_unit = None;
    for row in rows {
        let placed = || internal(format!("draft track {} has no place", row.track.row_track_id));
        let kind = row.track.row_side_kind.clone().ok_or_else(placed)?;
        let ordinal: u32 =
            non_negative(row.track.row_side_ordinal.ok_or_else(placed)?, "a track side's ordinal")?;
        let sheet_id = row.track.row_sheet_id.clone();
        let sheet_json = row.track_sheet.clone();
        let table_row = table_row(row, &kind, ordinal, &mut previous_unit)?;
        if sides.last().is_none_or(|(last_kind, last_ordinal, _)| {
            *last_kind != kind || *last_ordinal != ordinal
        }) {
            let side = bae_records::records::track_side_of(&kind, ordinal)
                .map_err(|reason| internal(format!("a track side: {reason}")))?;
            sides.push((kind, ordinal, TrackTableSide { side, runs: Vec::new() }));
        }
        let (_, _, side) = sides.last_mut().expect("the row's side was just pushed");
        let Some(sheet_id) = sheet_id else {
            side.runs.push(TrackTableRun::Track(table_row));
            continue;
        };
        match side.runs.last_mut() {
            Some(TrackTableRun::Sheet { sheet, rows }) if sheet.sheet_id == sheet_id => {
                rows.push(table_row)
            }
            _ => {
                let json = sheet_json.ok_or_else(|| {
                    internal(format!(
                        "track {} plays from sheet {sheet_id}, which has no caption",
                        table_row.track.id
                    ))
                })?;
                side.runs.push(TrackTableRun::Sheet {
                    sheet: sheet_of_json(&json)?,
                    rows: vec![table_row],
                });
            }
        }
    }
    Ok((!sides.is_empty()).then(|| sides.into_iter().map(|(_, _, side)| side).collect()))
}

/// One track row of the table, from its columns. `kind` and `ordinal` are its
/// side's; `previous_unit` is the unit the row before it plays.
fn table_row(
    row: PaneTracksRow,
    kind: &str,
    ordinal: u32,
    previous_unit: &mut Option<u32>,
) -> Result<TrackTableRow, ImportError> {
    let PaneTracksRow { track, track_artists, names_artist, previewing, .. } = row;
    let stored: bae_import_tables::import_state::StoredTrack =
        serde_json::from_str(&track.row_track).map_err(|error| {
            internal(format!("the draft track {}: {error}", track.row_track_id))
        })?;
    let draft_track = stored.track()?;
    let unplayed = || {
        internal(format!(
            "draft track {} plays {:?}, which is no audio unit of the folder",
            draft_track.edit.id, draft_track.edit.file
        ))
    };
    let unit_position: u32 =
        non_negative(track.row_unit_position.ok_or_else(unplayed)?, "a unit's place")?;
    if Some(unit_position) <= *previous_unit {
        return Err(internal(format!(
            "the draft's tracks are not the folder's audio units in order: one plays unit \
             {unit_position} after {previous_unit:?}"
        )));
    }
    *previous_unit = Some(unit_position);
    let (Some(unit_kind), Some(file), Some(path)) =
        (track.row_unit_kind, track.row_unit_file, track.row_unit_path)
    else {
        return Err(internal("an audio unit names no file".to_owned()));
    };
    let path = path_column::decode(path)?;
    let (source, target) = match unit_kind.as_str() {
        "standalone" => {
            (TrackSource::File { name: file }, bae_track_audio::PreviewTarget::whole_file(path))
        }
        "sheet_slice" => {
            let start = track
                .row_start_sample
                .ok_or_else(|| internal("a sheet slice has no start".to_owned()))?;
            (
                TrackSource::SheetSlice {
                    start_ms: non_negative(
                        track.row_cue_start_ms.ok_or_else(|| {
                            internal("a sheet slice has no start time".to_owned())
                        })?,
                        "a sheet slice's start time",
                    )?,
                },
                bae_track_audio::PreviewTarget::sample_range(
                    path,
                    non_negative(start, "a sheet slice's start sample")?,
                    track
                        .row_end_sample
                        .map(|end| non_negative(end, "a sheet slice's end sample"))
                        .transpose()?,
                ),
            )
        }
        other => return Err(internal(format!("an audio unit of unknown kind {other}"))),
    };
    let number: u32 = non_negative(
        track.row_number.ok_or_else(|| internal("a draft track has no number".to_owned()))?,
        "a track's number",
    )?;
    let position = bae_records::records::track_position_of(kind, ordinal, number)
        .map_err(|reason| internal(format!("a track side: {reason}")))?;
    let edit = draft_track.edit.as_edit();
    Ok(TrackTableRow {
        artist: bae_import_base::TrackArtistDisplay::of(
            &edit,
            track_artists.as_deref().map(super::artist_field_of_json).transpose()?,
            names_artist,
        )
        .map_err(ImportError::Database)?,
        artist_editable: true,
        track: edit,
        source,
        audition: TrackAudition::Preview(bae_import_base::FileAudition { target, previewing }),
        position: position.text(),
        length_ms: non_negative(
            track
                .row_unit_length_ms
                .ok_or_else(|| internal("an audio unit has no length".to_owned()))?,
            "an audio unit's length",
        )?,
        listed_length_ms: track
            .row_listed_ms
            .map(|ms| non_negative(ms, "a listed length"))
            .transpose()?,
    })
}

/// The files no track plays from, and the CUE sheets that carve no track of
/// the draft, as the table lists them; `None` when there are none.
pub fn files_of(
    rows: Vec<PaneUnplayedFilesRow>,
) -> Result<Option<Vec<MappingFileRow>>, ImportError> {
    let files = rows
        .into_iter()
        .map(|row| {
            let free = row.free;
            if free.unplayed_role == "track_sheet" {
                let json = free.unplayed_sheet.ok_or_else(|| {
                    internal(format!("track sheet {} has no caption", free.unplayed_file))
                })?;
                return sheet_of_json(&json).map(MappingFileRow::Sheet);
            }
            Ok(MappingFileRow::File(MappingFile {
                name: free.unplayed_file.clone(),
                file_id: free.unplayed_file,
                size: non_negative(free.unplayed_size, "a file's size")?,
                audition: None,
                role: carried_role(&free.unplayed_role)?,
            }))
        })
        .collect::<Result<Vec<_>, ImportError>>()?;
    Ok((!files.is_empty()).then_some(files))
}

/// The folder's images in the scan's order; `None` when it has none.
pub fn images_of(rows: Vec<PaneImagesRow>) -> Result<Option<Vec<MappingImage>>, ImportError> {
    let images = rows
        .into_iter()
        .map(|row| {
            let image = row.image;
            Ok(MappingImage {
                name: image.file_name().to_string(),
                file_id: image.relative_path().to_string(),
                file: bae_import_base::folder_scanner::FileVersion {
                    path: path_column::decode(image.absolute_path().to_vec())?,
                    size: non_negative(image.size(), "an image's size")?,
                    modified_at_ns: image.modified_at_ns(),
                },
            })
        })
        .collect::<Result<Vec<_>, ImportError>>()?;
    Ok((!images.is_empty()).then_some(images))
}

/// The audio an import of the draft leaves out, in the folder's order; `None`
/// where it takes all the folder's audio.
pub fn left_out_of(
    rows: Vec<DraftLeftOutFiles>,
) -> Result<Option<crate::LeftOutAudio>, ImportError> {
    let Some(count) = rows.first().map(|row| row.left_out_count) else { return Ok(None) };
    Ok(Some(crate::LeftOutAudio {
        file_count: non_negative(count, "the count of the audio an import leaves out")?,
        files: rows.into_iter().map(|row| row.unread.relative_path().to_string()).collect(),
    }))
}

impl ImportList {
    /// The mapping table the pane of the candidate at `key` shows, read once:
    /// the track table, the files no track plays, and the images.
    pub async fn load_mapping_table(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<MappingTable, ImportError> {
        let request = Some(key.clone());
        let (tracks, files, images, summary) = self
            .store
            .read(move |sql| {
                Ok((
                    bae_store::statement_rows(&sql, &PaneTracksParams { key: request.clone() })?,
                    bae_store::statement_rows(
                        &sql,
                        &PaneUnplayedFilesParams { key: request.clone() },
                    )?,
                    bae_store::statement_rows(&sql, &PaneImagesParams { key: request.clone() })?,
                    bae_store::statement_rows(&sql, &PaneSummaryParams { key: request })?,
                ))
            })
            .await?;
        let summary = super::pane::summary_of(summary)?
            .ok_or_else(|| internal("the draft of an imported candidate".to_owned()))?;
        mapping_table_of(&summary, tracks, files, images)
    }
}

/// The mapping table of a draft whose summary is `summary`, from the rows of
/// its track table, unplayed files and images.
pub fn mapping_table_of(
    summary: &crate::CandidateDraftSummary,
    tracks: Vec<PaneTracksRow>,
    files: Vec<PaneUnplayedFilesRow>,
    images: Vec<PaneImagesRow>,
) -> Result<MappingTable, ImportError> {
    Ok(MappingTable {
        images: images_of(images)?,
        track_sides: track_sides_of(tracks)?,
        files: files_of(files)?,
        track_count: summary.track_count,
        untitled_track_count: summary.untitled_track_count,
    })
}

#[cfg(test)]
impl ImportList {
    /// The audio the pane of the candidate at `key` says an import leaves out.
    pub(crate) async fn load_left_out_audio_for_test(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<Option<crate::LeftOutAudio>, ImportError> {
        let request = super::pane_read::PaneLeftOutParams { key: Some(key.clone()) };
        let rows =
            self.store.read(move |sql| Ok(bae_store::statement_rows(&sql, &request)?)).await?;
        left_out_of(rows.into_iter().map(|row| row.unread).collect())
    }
}

#[cfg(test)]
#[path = "mapping_rows_tests.rs"]
pub mod tests;
