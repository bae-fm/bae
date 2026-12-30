//! What a candidate's rip artifacts prove about its medium — the CD rip a
//! log, an AccurateRip report or a ripper's track sheet proves, and the rate
//! of its audio that rules a CD out — and the discs its logs and sheets hash
//! to, read as one, since the first decides whether the second is asked.

use crate::cue_sheet::CueSheet;
use crate::discid::{calculate_mb_discid_from_cue, SheetAudioDuration};
use crate::document_reading::{Document, LogReading, ReportReading};
use crate::folder_scanner::FileRole;
use crate::left_out::{FolderInputs, InputRead, LeftOut};
use bae_catalogs::rip::rate_ruling_out_cd;
use bae_catalogs::{AudioOrigin, AudioSource, CdProof};
use bae_identify::signals::{ComputedDiscId, DiscIdSignal};
use bae_records::DocumentKind;
use bae_types::audio_format::AudioFormat;
use bae_util::text_encoding::TextFileError;
use coven::LeasePlace;
use std::path::Path;
use tracing::{debug, trace};

/// The decoded text of the document at `path` in the person's folder, opened
/// in `place`: a cue sheet, a log or a report, read before coven records the
/// folder's files.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads a document of the person's folder before coven records it"
)]
pub fn read_document_text(
    path: &Path,
    place: LeasePlace,
) -> std::io::Result<bae_util::text_encoding::DecodedText> {
    let file = place.open(path)?;
    Ok(bae_util::text_encoding::read_text_file(&path.display().to_string(), file)?)
}

/// A rip document's text, or why it is left out: a read that failed, or a
/// document over the size bae reads whole, which is no use.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads the person's folder before coven records its files"
)]
pub fn read_document(path: &Path, place: LeasePlace) -> Result<String, LeftOut> {
    let file = place.open(path).map_err(|error| LeftOut::of(&error))?;
    bae_util::text_encoding::read_text_file(&path.display().to_string(), file)
        .map(|read| read.text)
        .map_err(|error| match error {
            TextFileError::TooLarge(error) => LeftOut::no_use(&error),
            TextFileError::Read(error) => LeftOut::of(&error),
        })
}

/// Whether a document is an AccurateRip report that found the disc: a line
/// `[AccurateRip ID: <id>] found.`, as CUETools writes into its `.accurip`
/// report. AccurateRip's database holds CDs alone, so a disc found in it is
/// a CD.
pub fn reports_accuraterip_found(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .any(|line| line.starts_with("[AccurateRip ID:") && line.ends_with("] found."))
}

/// What a candidate's rip artifacts say: the CD rip they prove and the rate
/// that rules one out, and the disc they hash to. One reading, because the
/// first decides the second — a track sheet laying out audio no CD could hold
/// hashes to a disc that never existed, and is not asked about. A download is
/// read with the tags, and is never a source this sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RipReading {
    pub origin: AudioOrigin,
    pub disc_id: DiscIdReading,
}

impl RipReading {
    /// Audio of `lengths` whose rip logs and sheets read as this.
    pub fn read_audio(
        self,
        lengths: bae_catalogs::reading::MeasuredLengths,
    ) -> bae_catalogs::reading::ReadAudio {
        let disc_ids = self.disc_id.computed().into_iter().map(|disc| disc.disc_id).collect();
        bae_catalogs::reading::ReadAudio::new(lengths, self.origin, disc_ids)
    }
}

/// The disc IDs a candidate's rip artifacts hash to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscIdReading {
    /// One per disc the logs and sheets describe, in reading order. Never
    /// empty.
    Computed(Vec<ComputedDiscId>),
    /// No log or sheet hashes to one.
    Absent,
    /// A sheet was there and the audio rules a CD out (see
    /// [`AudioOrigin::not_cd_rate`]), so it was not hashed.
    NotCdAudio,
}

impl DiscIdReading {
    /// The disc IDs, where any was computed.
    pub fn computed(self) -> Vec<ComputedDiscId> {
        match self {
            Self::Computed(discs) => discs,
            Self::Absent | Self::NotCdAudio => Vec::new(),
        }
    }

    /// The signal this reading is.
    pub fn into_signal(self) -> DiscIdSignal {
        match self {
            Self::Computed(discs) => DiscIdSignal::Computed { discs },
            Self::Absent => DiscIdSignal::Absent,
            Self::NotCdAudio => DiscIdSignal::NotCdAudio,
        }
    }
}

/// A rip log or an AccurateRip report.
pub struct RipDocument<'a> {
    path: &'a Path,
    /// The candidate-relative path, where the document is a folder's file.
    file: Option<&'a str>,
    source: RipSource<'a>,
}

/// Which of the two rip documents a document is, with what the scan read of
/// it where it is a folder's file.
pub enum RipSource<'a> {
    Log(Option<&'a LogReading>),
    Report(Option<&'a ReportReading>),
}

/// What a rip log or an AccurateRip report reads as.
pub enum RipFileReading {
    Log(LogReading),
    Report(ReportReading),
}

/// A track sheet with the measured length of every audio file it names.
pub struct RipSheet<'a> {
    sheet: &'a CueSheet,
    audio: Vec<SheetAudioDuration<'a>>,
    path: &'a Path,
    file: Option<&'a str>,
}

/// Everything of a candidate's that speaks to where its audio came from.
pub struct RipArtifacts<'a> {
    /// The logs, then the AccurateRip reports.
    documents: Vec<RipDocument<'a>>,
    /// The sheets that lay out the candidate's tracks.
    sheets: Vec<RipSheet<'a>>,
    /// The format of every one of the candidate's audio files.
    audio: Vec<&'a AudioFormat>,
}

/// Read the artifacts. Each log whose table of contents reads as a disc gives
/// a Disc ID and proves a CD rip — the most accurate Disc ID, since EAC and
/// XLD put the disc's sector offsets in it directly. Without one the proof is
/// an AccurateRip report or a sheet a CD ripper wrote. `read` reads the
/// audio's rate whatever proves a rip, and hashes the sheets unless the rate
/// rules a CD out and nothing proves one: every sheet except one beside a log
/// whose table of contents reads, because that disc is hashed already. A
/// folder holding one rip per disc yields one Disc ID per disc; when two files
/// hash to the same Disc ID, `read` keeps that Disc ID once. `reading_of`
/// gives what each document reads as, one after the other, and a document that
/// is left out says nothing, as though it were not there. `read` leaves out,
/// through `inputs`, a sheet's disc it cannot hash.
pub fn read(
    artifacts: RipArtifacts<'_>,
    reading_of: &dyn Fn(&RipDocument<'_>) -> RipFileReading,
    inputs: &FolderInputs,
) -> RipReading {
    let not_cd_rate = rate_ruling_out_cd(artifacts.audio.iter().copied());
    let mut discs: Vec<ComputedDiscId> = Vec::new();
    let mut read_logs: Vec<&RipDocument<'_>> = Vec::new();
    let mut report = None;
    for document in &artifacts.documents {
        let found = match reading_of(document) {
            RipFileReading::Log(LogReading::DiscId(disc_id)) => {
                keep_disc(&mut discs, disc_id, document.file);
                read_logs.push(document);
                false
            }
            RipFileReading::Log(LogReading::WithoutContents { accuraterip_found }) => {
                accuraterip_found
            }
            RipFileReading::Report(ReportReading::Report { found }) => found,
            RipFileReading::Log(LogReading::LeftOut(_))
            | RipFileReading::Report(ReportReading::LeftOut(_)) => false,
        };
        if found && report.is_none() {
            report = Some(document.file);
        }
    }

    let source = match (read_logs.first(), report) {
        (Some(log), _) => {
            Some(AudioSource::CdRip { proof: CdProof::RipLog, file: log.file.map(str::to_string) })
        }
        (None, Some(file)) => Some(AudioSource::CdRip {
            proof: CdProof::AccurateRipReport,
            file: file.map(str::to_string),
        }),
        (None, None) => {
            artifacts.sheets.iter().find(|sheet| sheet.sheet.ripper.is_some()).map(|sheet| {
                AudioSource::CdRip {
                    proof: CdProof::RipperSheet,
                    file: sheet.file.map(str::to_string),
                }
            })
        }
    };
    let origin = AudioOrigin { source, not_cd_rate };

    if origin.not_cd_rate.is_some() && !origin.is_cd_rip() {
        // Nothing proves a CD rip, so no log read.
        let disc_id = if artifacts.sheets.is_empty() {
            DiscIdReading::Absent
        } else {
            debug!("not hashing a track sheet whose audio no CD holds");
            DiscIdReading::NotCdAudio
        };
        return RipReading { origin, disc_id };
    }
    for sheet in &artifacts.sheets {
        if read_logs.iter().any(|log| log.path.parent() == sheet.path.parent()) {
            debug!("not hashing {:?}: a log beside it already hashed its disc", sheet.path);
            continue;
        }
        trace!("Retained audio lengths for {:?}: {:?}", sheet.path, sheet.audio);
        let hashed = inputs.read(InputRead::SheetDiscId, sheet.path, || {
            calculate_mb_discid_from_cue(sheet.sheet, &sheet.audio, "CUE/scanned audio")
                .map_err(|error| LeftOut::no_use(&error))
        });
        if let Ok(disc_id) = hashed {
            keep_disc(&mut discs, disc_id, sheet.file);
        }
    }
    let disc_id =
        if discs.is_empty() { DiscIdReading::Absent } else { DiscIdReading::Computed(discs) };
    RipReading { origin, disc_id }
}

/// Add a disc ID read off `file`, unless another file already hashed to it.
pub fn keep_disc(discs: &mut Vec<ComputedDiscId>, disc_id: String, file: Option<&str>) {
    if let Some(kept) = discs.iter().find(|kept| kept.disc_id == disc_id) {
        debug!(
            disc_id,
            kept_from = ?kept.source_file,
            again_from = ?file,
            "two rip files hash to one Disc ID; it is kept once"
        );
        return;
    }
    discs.push(ComputedDiscId { disc_id, source_file: file.map(str::to_string) });
}

/// The documents a rip reading reads, logs first: a log's table of contents
/// is the Disc ID as well as the proof, which a report is not.
pub const RIP_DOCUMENTS: [DocumentKind; 2] =
    [DocumentKind::RipLog, DocumentKind::AccurateRipReport];

/// Whether a rip reading of a library release opens a file of `role`: each
/// track sheet, which categorizing the release's files parses, and each rip
/// document. Audio is read by the facts its import stored.
pub fn opens_library_file(role: &bae_records::ReleaseFileRole) -> bool {
    use bae_records::ReleaseFileRole;
    match role {
        ReleaseFileRole::TrackSheet => true,
        ReleaseFileRole::Document(kind) => RIP_DOCUMENTS.contains(kind),
        ReleaseFileRole::Audio
        | ReleaseFileRole::Artwork
        | ReleaseFileRole::DamagedImage
        | ReleaseFileRole::Other => false,
    }
}

/// Read a folder's files as its scan stored them: the track sheets it parsed
/// and what it read of each log and report, so this opens no file. Only the
/// sheets that carve are read: one the person took out of the tracklist
/// describes a disc this folder is no longer presenting. A folder whose sheet
/// is unbound can still identify itself from its log. Each disc and proof
/// names the file it was read off.
pub fn read_rip_artifacts(
    categorized: &crate::folder_scanner::CategorizedFiles,
    inputs: &FolderInputs,
) -> RipReading {
    read_categorized(
        categorized,
        |file| Some(&file.relative_path),
        &|document| {
            const READ: &str = "a scan reads each log and report of a release it offers";
            match document.source {
                RipSource::Log(reading) => RipFileReading::Log(reading.expect(READ).clone()),
                RipSource::Report(reading) => RipFileReading::Report(reading.expect(READ).clone()),
            }
        },
        inputs,
    )
}

/// Read a library release's files as [`read_rip_artifacts`] reads a folder's
/// (see [`crate::folder_scanner::categorize_library_files`]), reading each log
/// and report from `documents`. A library release's signals name none of its
/// files.
pub fn read_library_rip_artifacts(
    categorized: &crate::folder_scanner::CategorizedFiles,
    documents: &crate::library_documents::LibraryDocuments,
    inputs: &FolderInputs,
) -> RipReading {
    read_categorized(
        categorized,
        |_| None,
        &|document| {
            let text = documents.text(document.path).text;
            match document.source {
                RipSource::Log(_) => {
                    RipFileReading::Log(LogReading::of(document.path, &text, inputs))
                }
                RipSource::Report(_) => RipFileReading::Report(ReportReading::of(&text)),
            }
        },
        inputs,
    )
}

/// Read `categorized`'s rip files, `named` giving the name each disc and
/// proof carries of the file it was read off.
pub fn read_categorized(
    categorized: &crate::folder_scanner::CategorizedFiles,
    named: fn(&crate::folder_scanner::ScannedFile) -> Option<&str>,
    reading_of: &dyn Fn(&RipDocument<'_>) -> RipFileReading,
    inputs: &FolderInputs,
) -> RipReading {
    let logs = categorized.files.iter().filter_map(|entry| match &entry.role {
        FileRole::Document(Document::RipLog(reading)) => {
            Some((entry, RipSource::Log(reading.as_ref())))
        }
        _ => None,
    });
    let reports = categorized.files.iter().filter_map(|entry| match &entry.role {
        FileRole::Document(Document::AccurateRipReport(reading)) => {
            Some((entry, RipSource::Report(reading.as_ref())))
        }
        _ => None,
    });
    let documents = logs
        .chain(reports)
        .map(|(entry, source)| {
            trace!("Reading rip document: {:?}", entry.file.version.path);
            RipDocument { path: &entry.file.version.path, file: named(&entry.file), source }
        })
        .collect();
    let carving = categorized.carving_sheets();
    let sheets = carving
        .iter()
        .map(|bound| RipSheet {
            sheet: bound.sheet,
            audio: bound
                .audio_files
                .iter()
                .map(|(file_reference, audio)| SheetAudioDuration {
                    file_reference,
                    duration_ms: audio
                        .source_audio
                        .as_ref()
                        .expect("a categorized audio file retains its scan facts")
                        .duration_ms,
                })
                .collect(),
            path: &bound.file.version.path,
            file: named(bound.file),
        })
        .collect();
    read(
        RipArtifacts {
            documents,
            sheets,
            audio: categorized
                .audio()
                .filter_map(|file| file.source_audio.as_ref())
                .map(|audio| &audio.format)
                .collect(),
        },
        reading_of,
        inputs,
    )
}

#[cfg(test)]
#[path = "rip_reading_tests.rs"]
pub mod tests;
