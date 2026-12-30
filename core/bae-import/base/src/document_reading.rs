//! What matching takes of a rip log, an AccurateRip report and a text file. A
//! scan reads each of them once and stores this with the file, so matching a
//! folder opens none of them.

use crate::discid::discid_from_log_text;
use crate::left_out::{FolderInputs, InputRead, LeftOut, Unread};
use crate::rip_reading::reports_accuraterip_found;
use bae_records::DocumentKind;
use coven::LeasePlace;
use std::path::Path;

/// How many bytes of a text file matching reads.
const MAX_TEXT_FILE_BYTES: u64 = 100 * 1024;

/// A document of a release by its kind, with what a scan read of it where
/// matching takes something from that kind. `None` for the files of a library
/// release, which matching reads itself.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Document {
    /// A CUE sheet that could not be parsed or has no audio beside it.
    CueSheet,
    Playlist,
    RipLog(Option<LogReading>),
    AccurateRipReport(Option<ReportReading>),
    /// Any other text.
    Text(Option<TextReading>),
}

/// What one read of a rip log gave.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogReading {
    /// Its table of contents hashes to this Disc ID, which proves a CD rip.
    DiscId(String),
    /// It has no table of contents, so it states no disc, and whether its
    /// text has the AccurateRip line that proves a rip.
    WithoutContents { accuraterip_found: bool },
    /// It was left out, so it says nothing.
    LeftOut(Unread),
}

/// What one read of an AccurateRip report gave.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportReading {
    /// Whether it found the disc.
    Report { found: bool },
    /// It was left out, so it says nothing.
    LeftOut(Unread),
}

/// What one read of a text file gave.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextReading {
    /// The lines of its first 100 KB: each that has more than spaces, without
    /// the spaces at its ends.
    Lines(Vec<String>),
    /// It was left out, so it says nothing.
    LeftOut(Unread),
}

impl LogReading {
    /// What the rip log at `path` says, whose text is `text`. A table of
    /// contents that describes no disc leaves the log out through `inputs`.
    pub fn of(path: &Path, text: &str, inputs: &FolderInputs) -> Self {
        let disc_id = inputs.read(InputRead::RipLogDiscId, path, || {
            discid_from_log_text(text).map_err(|error| LeftOut::no_use(&error))
        });
        match disc_id {
            Ok(Some(disc_id)) => Self::DiscId(disc_id),
            Ok(None) => {
                tracing::warn!("LOG {path:?} holds no table of contents, so it states no disc");
                Self::WithoutContents { accuraterip_found: reports_accuraterip_found(text) }
            }
            Err(unread) => Self::LeftOut(unread),
        }
    }
}

impl ReportReading {
    /// What the AccurateRip report `text` says.
    pub fn of(text: &str) -> Self {
        Self::Report { found: reports_accuraterip_found(text) }
    }
}

impl TextReading {
    /// The lines of the text file whose first bytes decode as `text`.
    fn of(text: &str) -> Self {
        Self::Lines(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect(),
        )
    }
}

impl Document {
    /// A document of `kind` that no scan read.
    pub fn unread(kind: DocumentKind) -> Self {
        match kind {
            DocumentKind::CueSheet => Self::CueSheet,
            DocumentKind::Playlist => Self::Playlist,
            DocumentKind::RipLog => Self::RipLog(None),
            DocumentKind::AccurateRipReport => Self::AccurateRipReport(None),
            DocumentKind::Text => Self::Text(None),
        }
    }

    pub fn kind(&self) -> DocumentKind {
        match self {
            Self::CueSheet => DocumentKind::CueSheet,
            Self::Playlist => DocumentKind::Playlist,
            Self::RipLog(_) => DocumentKind::RipLog,
            Self::AccurateRipReport(_) => DocumentKind::AccurateRipReport,
            Self::Text(_) => DocumentKind::Text,
        }
    }

    /// Whether a scan read the file for matching.
    pub fn is_read(&self) -> bool {
        match self {
            Self::CueSheet | Self::Playlist => false,
            Self::RipLog(reading) => reading.is_some(),
            Self::AccurateRipReport(reading) => reading.is_some(),
            Self::Text(reading) => reading.is_some(),
        }
    }

    /// Why the scan's read left the file out, where it did.
    pub fn left_out(&self) -> Option<Unread> {
        match self {
            Self::RipLog(Some(LogReading::LeftOut(why)))
            | Self::AccurateRipReport(Some(ReportReading::LeftOut(why)))
            | Self::Text(Some(TextReading::LeftOut(why))) => Some(*why),
            Self::CueSheet
            | Self::Playlist
            | Self::RipLog(_)
            | Self::AccurateRipReport(_)
            | Self::Text(_) => None,
        }
    }

    /// Whether a later read of the same file could say something else.
    pub fn read_failed(&self) -> bool {
        self.left_out() == Some(Unread::Failed)
    }
}

/// The document of `kind` at `path` in the person's folder, opened in `place`
/// and read where matching takes something from its kind. A file that can't be
/// used is left out through `inputs`.
pub fn read(kind: DocumentKind, path: &Path, place: LeasePlace, inputs: &FolderInputs) -> Document {
    match kind {
        DocumentKind::CueSheet | DocumentKind::Playlist => Document::unread(kind),
        DocumentKind::RipLog => Document::RipLog(Some(
            match read_counted(InputRead::RipLog, path, inputs, || {
                crate::rip_reading::read_document(path, place)
            }) {
                Ok(text) => LogReading::of(path, &text, inputs),
                Err(unread) => LogReading::LeftOut(unread),
            },
        )),
        DocumentKind::AccurateRipReport => Document::AccurateRipReport(Some(
            read_counted(InputRead::AccurateRipReport, path, inputs, || {
                crate::rip_reading::read_document(path, place)
            })
            .map_or_else(ReportReading::LeftOut, |text| ReportReading::of(&text)),
        )),
        DocumentKind::Text => Document::Text(Some(
            read_counted(InputRead::TextFile, path, inputs, || {
                read_capped_text(path, place).map_err(|error| LeftOut::of(&error))
            })
            .map_or_else(TextReading::LeftOut, |text| TextReading::of(&text)),
        )),
    }
}

/// The text `read` gives of the document at `path`, read as `input`, which a
/// test can count.
fn read_counted(
    input: InputRead,
    path: &Path,
    inputs: &FolderInputs,
    read: impl FnOnce() -> Result<String, LeftOut>,
) -> Result<String, Unread> {
    #[cfg(any(test, feature = "test-instrumentation"))]
    crate::test_reads::record_input(input, path);
    inputs.read(input, path, read)
}

/// Read a text file, capped and decoded whatever its encoding. A file that
/// cannot be opened or read, one that left the folder after the listing
/// included, is an error.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads the person's folder before coven records its files"
)]
fn read_capped_text(path: &Path, place: LeasePlace) -> std::io::Result<String> {
    use std::io::Read;

    let file = place.open(path)?;
    let mut buf = Vec::new();
    (&*file).take(MAX_TEXT_FILE_BYTES).read_to_end(&mut buf)?;
    Ok(bae_util::text_encoding::decode_text(&buf).text)
}

#[cfg(test)]
#[path = "document_reading_tests.rs"]
mod tests;
