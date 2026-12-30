//! The inputs of a folder, or of a library release, that identification
//! takes, and what happens to one that can't be read: it is logged, reported
//! to the crash reporter and left out, and identification goes on with the
//! others. A scan reads a folder's rip logs, AccurateRip reports and text
//! files, and identification reads the rest. The report has typed fields
//! alone, since a file's name, path and text stay on the device.
//! No part of an input left out is used, since a Disc ID of part of a table
//! or the clues of part of a file can match another release.
//!
//! Every read of an input goes through [`FolderInputs::read`], or, where the
//! read is awaited, ends in [`FolderInputs::leave_out`] or, for one that
//! panicked, [`FolderInputs::leave_out_unfinished`].

use crate::VolumeKind;
use bae_diagnostics::{Diagnostics, ErrorFields, TypedError};
use bae_util::content_type_hint::ContentTypeHint;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// What an input was being read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputRead {
    RipLog,
    RipLogDiscId,
    AccurateRipReport,
    SheetDiscId,
    TextFile,
    ArtworkImage,
    LibraryFile,
    Cover,
}

impl InputRead {
    /// The step the crash reporter is told of.
    fn operation(self) -> &'static str {
        match self {
            Self::RipLog => "read inputs: rip log",
            Self::RipLogDiscId => "read inputs: rip log Disc ID",
            Self::AccurateRipReport => "read inputs: AccurateRip report",
            Self::SheetDiscId => "identify: CUE sheet Disc ID",
            Self::TextFile => "read inputs: text file",
            Self::ArtworkImage => "identify: artwork image",
            Self::LibraryFile => "identify: library release file",
            Self::Cover => "identify: library release cover",
        }
    }
}

/// Whether another read of an input that was left out could give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unread {
    /// The read failed, as at a drive error, or panicked: a fault of reading
    /// the file then, which says nothing of the file.
    Failed,
    /// The file is no use, such as a log whose table of contents describes no
    /// disc or a file over the size bae reads whole: a fact of the file, which
    /// another read of the same bytes finds again.
    NoUse,
}

/// Why an input was left out.
#[derive(Debug)]
pub struct LeftOut {
    /// The whole error, which can name the person's files and quote them, for
    /// the log on this device.
    logged: String,
    /// What the report says of the reason.
    fields: ErrorFields,
    unread: Unread,
}

impl LeftOut {
    /// A read that failed with `error`, told in the log in its own words.
    pub fn of(error: &(impl TypedError + ?Sized)) -> Self {
        Self::logged_as(error.to_string(), error)
    }

    /// A read that failed with `error`, told in the log as `logged`.
    pub fn logged_as(logged: String, error: &(impl TypedError + ?Sized)) -> Self {
        Self { logged, fields: ErrorFields::of(error), unread: Unread::Failed }
    }

    /// A file that is no use, for `error`.
    pub fn no_use(error: &(impl TypedError + ?Sized)) -> Self {
        Self { unread: Unread::NoUse, ..Self::of(error) }
    }
}

/// An image read on the blocking pool hands its reason back as its error: the
/// image's fault, not a bug of the work.
impl coven::task::CarriesBug for LeftOut {
    fn bug(&self) -> Option<&coven::task::Bug> {
        None
    }
}

/// The reads of one pass's inputs: what each one left out is told to, and
/// which files they were.
pub struct FolderInputs {
    diagnostics: Diagnostics,
    /// The volume that the scan found the inputs' watched folder on, which is
    /// stored: asking the system again can wait on a share that went away, and
    /// a mount that is gone reads as a local disk. `None` for the files of a
    /// library release, which have no watched folder.
    volume: Option<VolumeKind>,
    left_out: std::sync::Mutex<HashSet<PathBuf>>,
}

impl FolderInputs {
    pub fn new(diagnostics: Diagnostics, volume: Option<VolumeKind>) -> Self {
        Self { diagnostics, volume, left_out: Default::default() }
    }

    /// What `read` gives of the input at `path`. Where it fails or panics, the
    /// input is left out, and this says whether another read could give it.
    pub fn read<T>(
        &self,
        input: InputRead,
        path: &Path,
        read: impl FnOnce() -> Result<T, LeftOut>,
    ) -> Result<T, Unread> {
        match bae_util::task_failure::caught_sync(input.operation(), read) {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(why)) => {
                let unread = why.unread;
                self.leave_out(input, path, why);
                Err(unread)
            }
            Err(bug) => {
                let bug = self.diagnostics.panicked(bug);
                self.leave_out_unfinished(input, path, &bug);
                Err(Unread::Failed)
            }
        }
    }

    /// Leave out the input at `path`, whose read as `input` failed for `why`.
    pub fn leave_out(&self, input: InputRead, path: &Path, why: LeftOut) {
        let LeftOut { logged, mut fields, unread: _ } = why;
        if let Some(extension) = path.extension().and_then(|extension| extension.to_str()) {
            fields.set("file_format", &ContentTypeHint::from_extension(extension));
        }
        if let Some(volume) = self.volume {
            fields.set("on_network_volume", &(volume == VolumeKind::Network));
        }
        self.diagnostics.report_bug_logged_as(
            input.operation(),
            &format_args!("left out {}: {logged}", path.display()),
            &fields,
        );
        self.remember(path);
    }

    /// Leave out the input at `path`, whose read as `input` ended without a
    /// result for `why`. Its panic has been reported already, by the panic
    /// hook, so this only logs.
    pub fn leave_out_unfinished(&self, input: InputRead, path: &Path, why: &dyn std::fmt::Display) {
        tracing::error!(operation = input.operation(), "left out {}: {why}", path.display());
        self.remember(path);
    }

    fn remember(&self, path: &Path) {
        self.left_out.lock().expect("left-out inputs lock poisoned").insert(path.to_path_buf());
    }

    /// Whether a read of the file at `path` left it out.
    pub fn left_out(&self, path: &Path) -> bool {
        self.left_out.lock().expect("left-out inputs lock poisoned").contains(path)
    }

    /// Whether every input read so far was read.
    pub fn all_read(&self) -> bool {
        self.left_out.lock().expect("left-out inputs lock poisoned").is_empty()
    }
}

/// Inputs whose reports a test reads back.
#[cfg(any(test, feature = "test-utils"))]
pub fn reporting_inputs() -> (FolderInputs, std::sync::Arc<bae_diagnostics::RecordingBugReporter>) {
    let bugs = std::sync::Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(bugs.clone());
    (FolderInputs::new(diagnostics, None), bugs)
}

/// Inputs whose reports go nowhere.
#[cfg(any(test, feature = "test-utils"))]
pub fn unreported_inputs() -> FolderInputs {
    FolderInputs::new(Diagnostics::noop(), None)
}

/// The fields of each report of `bugs`, as names and values.
#[cfg(any(test, feature = "test-utils"))]
pub fn report_fields(
    bugs: &bae_diagnostics::RecordingBugReporter,
) -> Vec<Vec<(&'static str, String)>> {
    bugs.report_fields().iter().map(ErrorFields::recorded).collect()
}

#[cfg(test)]
#[path = "left_out_tests.rs"]
pub mod tests;
