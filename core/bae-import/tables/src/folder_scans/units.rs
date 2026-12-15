//! `insert_units` writes a candidate's audio layout in the same write as its
//! file rows: the audio units in play order, each one's length and preview
//! range, and the audio files the person can bind to each FILE line of a
//! track sheet.

use super::*;
use bae_import_base::folder_scanner::{CategorizedFiles, SheetBindingOffer};
use bae_import_base::types::AudioFile;
use bae_import_base::CandidateKey;

/// The columns of a unit that plays a slice of a CUE sheet's audio, which a
/// unit that plays a whole file leaves empty.
struct SliceColumns<'a> {
    /// The sheet the slice is a track of.
    sheet_id: &'a str,
    /// The slice's place among the sheet's playable tracks.
    index: i64,
    /// The slice's track's place among all of the sheet's tracks.
    cue_position: i64,
    /// The audio file the slice's pregap is in, where it has one of audio.
    pregap_file_id: Option<&'a str>,
    /// The sample the slice starts at in its audio.
    start: i64,
    /// The sample the slice ends at, or `None` when it plays to the audio's end.
    end: Option<i64>,
}

coven::write!(
    InsertUnit(
        watched_folder_path: &'p [u8],
        candidate_path: &'p bae_import_base::CandidateKey,
        position: i64,
        file_kind: &'static str,
        file_id: &'p str,
        sheet_id: Option<&'p str>,
        slice_index: Option<i64>,
        cue_track_position: Option<i64>,
        duration_ms: i64,
        start_sample: Option<i64>,
        end_sample: Option<i64>,
        disc: Option<u32>,
        number: u32,
        pregap_file_id: Option<&'p str>,
    ),
    r#"
    INSERT INTO scan_candidate_unit
        (watched_folder_path, candidate_path, position, file_kind, file_id, sheet_id,
         slice_index, cue_track_position, duration_ms, start_sample, end_sample, disc, number,
         pregap_file_id)
    VALUES (:watched_folder_path, :candidate_path, :position, :file_kind, :file_id, :sheet_id,
        :slice_index, :cue_track_position, :duration_ms, :start_sample, :end_sample, :disc,
        :number, :pregap_file_id)
"#
);

coven::write!(
    InsertSheetOffer(
        watched_folder_path: &'p [u8],
        candidate_path: &'p bae_import_base::CandidateKey,
        sheet_relative_path: &'p str,
        file_reference: &'p str,
        audio_relative_path: &'p str,
        offer: &'static str,
        codec: Option<&'p str>,
    ),
    r#"
    INSERT INTO scan_candidate_sheet_offer
        (watched_folder_path, candidate_path, sheet_relative_path, file_reference,
         audio_relative_path, offer, codec)
    VALUES (:watched_folder_path, :candidate_path, :sheet_relative_path, :file_reference,
        :audio_relative_path, :offer, :codec)
"#
);

/// Write the units and sheet offers of `files`, the files of the candidate
/// `candidate_path`. `insert_candidate_files` writes their file rows first,
/// in the same write, and `scan_candidate_file` refuses an audio file without
/// the facts the scan measured, so every audio file here has them.
pub(super) fn insert_units(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    candidate_path: &CandidateKey,
    files: &CategorizedFiles,
) -> Result<(), DbError> {
    let unreadable =
        |what: &str, error: bae_import_base::ImportError| DbError::unreadable(what, error);
    let durations = bae_import_base::probe::source_durations(files)
        .map_err(|error| unreadable("the audio lengths of a candidate's files", error))?;
    let carving = files.carving_sheets();
    for (position, track) in
        bae_import_base::audio_layout::folder_tracks(files).into_iter().enumerate()
    {
        let duration_ms = durations
            .duration_of(&track.file)
            .ok_or_else(|| DbError::unreadable("the length of an audio unit", &track.file))?;
        let (file_kind, slice) = match &track.file {
            AudioFile::Standalone { .. } => ("standalone", None),
            AudioFile::SheetSlice { sheet_id, index, .. } => {
                let sheet = carving
                    .iter()
                    .find(|sheet| sheet.file.relative_path == *sheet_id)
                    .ok_or_else(|| DbError::unreadable("the sheet of an audio unit", sheet_id))?;
                let (cue_position, cue_track) =
                    sheet.sheet.playable_tracks_with_positions().nth(*index as usize).ok_or_else(
                        || DbError::unreadable("the CUE track of an audio unit", index),
                    )?;
                let audio = sheet.audio_for(cue_track);
                let rate = u64::try_from(
                    audio
                        .source_audio
                        .as_ref()
                        .expect("a scanned audio file has source facts")
                        .format
                        .sample_rate_hz,
                )
                .map_err(|error| {
                    DbError::unreadable("a sample rate", (&audio.relative_path, error))
                })?;
                let slice = SliceColumns {
                    sheet_id,
                    index: i64::from(*index),
                    cue_position: cue_position as i64,
                    pregap_file_id: sheet
                        .pregap_audio_for(cue_track)
                        .map(|audio| audio.relative_path.as_str()),
                    start: to_i64(
                        bae_import_base::cue_sheet::cue_frames_to_samples(
                            cue_track.start_cue_frames,
                            rate,
                        ),
                        "a slice's start",
                    )?,
                    end: cue_track
                        .end_cue_frames
                        .map(|frames| {
                            to_i64(
                                bae_import_base::cue_sheet::cue_frames_to_samples(frames, rate),
                                "a slice's end",
                            )
                        })
                        .transpose()?,
                };
                ("sheet_slice", Some(slice))
            }
        };
        sql.run(&InsertUnitParams {
            watched_folder_path: &coven::path_bytes(watched_folder_path),
            candidate_path,
            position: position as i64,
            file_kind,
            file_id: track.file.file_id(),
            sheet_id: slice.as_ref().map(|slice| slice.sheet_id),
            slice_index: slice.as_ref().map(|slice| slice.index),
            cue_track_position: slice.as_ref().map(|slice| slice.cue_position),
            duration_ms: to_i64(duration_ms, "an audio unit's length")?,
            start_sample: slice.as_ref().map(|slice| slice.start),
            end_sample: slice.as_ref().and_then(|slice| slice.end),
            disc: track.disc,
            number: track.number.get(),
            pregap_file_id: slice.as_ref().and_then(|slice| slice.pregap_file_id),
        })?;
    }
    for sheet in files.track_sheets() {
        for reference in files.sheet_binding_options(&sheet.file.relative_path) {
            for option in reference.options {
                let (offer, codec) = match &option.offer {
                    SheetBindingOffer::Offered => ("offered", None),
                    SheetBindingOffer::RefusedTiming => ("refused_timing", None),
                    SheetBindingOffer::RefusedCodec { codec } => {
                        ("refused_codec", Some(codec.as_str()))
                    }
                    SheetBindingOffer::RefusedUnreadable => ("refused_unreadable", None),
                };
                sql.run(&InsertSheetOfferParams {
                    watched_folder_path: &coven::path_bytes(watched_folder_path),
                    candidate_path,
                    sheet_relative_path: &sheet.file.relative_path,
                    file_reference: &reference.file_reference,
                    audio_relative_path: &option.file_id,
                    offer,
                    codec,
                })?;
            }
        }
    }
    Ok(())
}

/// One stored audio unit, as a test reads it.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, PartialEq, Eq)]
pub struct StoredUnit {
    pub file_id: String,
    pub sheet_id: Option<String>,
    pub slice_index: Option<u32>,
    pub duration_ms: u64,
    pub start_sample: Option<u64>,
    pub end_sample: Option<u64>,
    pub disc: Option<u32>,
    pub number: u32,
}

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    /// The blank cover stored for the candidates reading `content_hash`'s
    /// files.
    pub async fn blank_cover_file_for_test(&self, content_hash: &str) -> Option<String> {
        let content_hash = content_hash.to_owned();
        self.store
            .read(move |sql| {
                let cover = super::test_reads::BlankCoverParams { content_hash };
                Ok(bae_store::statement_row(&sql, &cover)?.blank_cover_file)
            })
            .await
            .unwrap()
    }

    /// The units stored for the candidates reading `content_hash`'s files, in
    /// play order.
    pub async fn load_units_for_test(&self, content_hash: &str) -> Vec<StoredUnit> {
        let content_hash = content_hash.to_owned();
        self.store
            .read(move |sql| {
                let units = super::test_reads::StoredCandidateUnitsParams { content_hash };
                Ok(bae_store::statement_rows(&sql, &units)?
                    .into_iter()
                    .map(|unit| StoredUnit {
                        file_id: unit.file_id,
                        sheet_id: unit.sheet_id,
                        slice_index: unit.slice_index,
                        duration_ms: unit.duration_ms,
                        start_sample: unit.start_sample,
                        end_sample: unit.end_sample,
                        disc: unit.disc,
                        number: unit.number,
                    })
                    .collect::<Vec<_>>())
            })
            .await
            .unwrap()
    }
}

#[cfg(test)]
#[path = "units_tests.rs"]
pub mod tests;
