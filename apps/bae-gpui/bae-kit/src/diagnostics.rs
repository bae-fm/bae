//! The GPUI app's nonfatal bug reports.

use std::{
    any::type_name,
    backtrace::Backtrace,
    error::Error,
    fmt::{self, Debug, Display},
    sync::Arc,
};

use crate::{
    bridge_words::{BridgeErrorDetails, DisplayError, LocalizedFailure},
    strings::Strings,
    BridgeError, BridgeErrorCategory, BugReporter, CauseChain, ErrorFields, TypedError,
};

/// What the app's code says of a bug.
pub struct AppBug {
    /// The description that leaves the device. It is `&'static str` because an error's text can
    /// contain music paths, tag values or credentials, and text that the program composes while
    /// it runs is no `&'static str`.
    detail: &'static str,
    local: Option<LocalDetail>,
}

/// What the log adds to a bug's description.
enum LocalDetail {
    Text(String),
    /// The error the bug is of. Its type's name leaves the device with the description, and its
    /// fields, which have none of its text.
    Error {
        type_name: &'static str,
        text: String,
        fields: ErrorFields,
    },
}

impl AppBug {
    /// A bug whose `local_detail` only the log and the screen show.
    pub fn with_local_detail(detail: &'static str, local_detail: impl Display) -> Self {
        Self { detail, local: Some(LocalDetail::Text(local_detail.to_string())) }
    }

    /// A bug that `error` is: its text and causes stay on the device.
    pub fn of_error<E: Error + TypedError + 'static>(detail: &'static str, error: &E) -> Self {
        let text = CauseChain(error).to_string();
        let fields = ErrorFields::of(error);
        let local = LocalDetail::Error { type_name: type_name::<E>(), text, fields };
        Self { detail, local: Some(local) }
    }

    /// The part of the bug that leaves the device.
    fn upload_description(&self) -> String {
        match &self.local {
            Some(LocalDetail::Error { type_name, .. }) => format!("{} ({type_name})", self.detail),
            Some(LocalDetail::Text(_)) | None => self.detail.to_owned(),
        }
    }

    /// What the report says of the bug's error: none, when the bug is of no error.
    fn fields(&self) -> ErrorFields {
        match &self.local {
            Some(LocalDetail::Error { fields, .. }) => fields.clone(),
            Some(LocalDetail::Text(_)) | None => ErrorFields::default(),
        }
    }
}

impl From<&'static str> for AppBug {
    fn from(detail: &'static str) -> Self {
        Self { detail, local: None }
    }
}

/// The whole bug, as the log keeps it and the screen shows it.
impl Display for AppBug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.upload_description())?;
        match &self.local {
            Some(LocalDetail::Text(text) | LocalDetail::Error { text, .. }) => {
                write!(f, ": {text}")
            }
            None => Ok(()),
        }
    }
}

/// What the app's code reports its bugs to.
#[derive(Clone)]
pub struct BugReports(Arc<dyn BugReporter>);

impl BugReports {
    pub fn new(reporter: Arc<dyn BugReporter>) -> Self {
        Self(reporter)
    }

    /// Report a bug to the log at error level, with its stack, and to the crash reporter as a
    /// non-fatal event.
    pub fn report(&self, operation: &'static str, bug: impl Into<AppBug>) {
        let bug = bug.into();
        let backtrace = Backtrace::force_capture();
        tracing::error!(target: "bae_gpui", operation, detail = %bug, %backtrace, "The GPUI app reported a bug");
        self.0.report(operation, &bug.upload_description(), &bug.fields());
    }

    /// Reports `error`, which `operation` ended with, as the bug `detail`, as
    /// [`report`](Self::report) does. A silent error is no bug, and this logs it at debug level.
    pub fn report_bug_unless_silent(
        &self,
        operation: &'static str,
        detail: &'static str,
        error: &BridgeError,
    ) {
        if error.is_silent() {
            DisplayError::log_silent(&format!("{operation} failed"), error);
            return;
        }
        self.report(operation, AppBug::of_error(detail, error));
    }

    /// What to show of `error`, which
    /// [`report_bug_unless_silent`](Self::report_bug_unless_silent) reports as a bug: none for a
    /// silent error.
    pub fn report_failure_as_bug(
        &self,
        operation: &'static str,
        detail: &'static str,
        error: &BridgeError,
        strings: &Strings,
    ) -> Option<DisplayError> {
        self.report_bug_unless_silent(operation, detail, error);
        error.display_error(strings)
    }

    /// What to show of `error`, which `operation` ended with. An error that core files as a bug
    /// of bae's own is reported as [`report_failure_as_bug`](Self::report_failure_as_bug) does.
    pub fn report_if_bug(
        &self,
        operation: &'static str,
        detail: &'static str,
        error: &BridgeError,
        strings: &Strings,
    ) -> Option<DisplayError> {
        if matches!(error, BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, .. })
        {
            return self.report_failure_as_bug(operation, detail, error, strings);
        }
        error.failure(&format!("{operation} failed"), strings)
    }
}

/// A read of the save formats that could not be ended.
pub fn warn_save_formats(detail: &str) {
    tracing::warn!(detail, "Save formats");
}

/// A write that waited for the one before it until its window closed, so it was never sent.
pub fn warn_unsent_write(error: &dyn Display) {
    tracing::warn!(%error, "The window closed before an edit was sent");
}

/// A field whose write was answered after it or its window had gone, with nothing left to show.
pub fn debug_answered_field_gone(error: &dyn Display) {
    tracing::debug!(%error, "A write was answered after its field had gone");
}

pub fn warn_restore_code_print(detail: &str) {
    tracing::warn!(detail, "Print the restore code");
}

pub fn warn_file_picker(detail: &str) {
    tracing::warn!(detail, "Desktop file picker");
}

pub fn debug_file_picker(detail: &str) {
    tracing::debug!(detail, "Desktop file picker");
}

/// A preference of this device that was not saved, which the app's error alert shows.
pub fn error_preference_save(path: &std::path::Path, error: &std::io::Error) {
    tracing::error!(path = %path.display(), %error, "Save a device preference");
}

/// A preference of this device that can't be read, which the app says on screen.
pub fn error_preference_read(path: &std::path::Path, error: &std::io::Error) {
    tracing::error!(path = %path.display(), %error, "Read a device preference");
}

/// A folder chosen to import that can't be read, which the app's error alert shows.
pub fn error_folder_read(path: &std::path::Path, error: &std::io::Error) {
    tracing::error!(path = %path.display(), %error, "Read a folder to import");
}

/// The failure of a write that a later choice of the same setting replaced, so nothing shows it.
pub fn warn_replaced_write(operation: &str, error: &crate::BridgeError) {
    tracing::warn!(operation, ?error, "A replaced write failed");
}

/// The Discogs status says a key is saved, and the keyring has none.
pub fn warn_discogs_key_missing() {
    tracing::warn!("The Discogs status says a key is saved, but the keyring returned none");
}

/// An error that the app's error alert already shows or has waiting.
pub fn info_repeated_error(line: &str) {
    tracing::info!(line, "An error alert already says this");
}

/// A screen reader's request to set a slider that gives no number.
pub fn warn_slider_value(slider: &str, data: impl Debug) {
    tracing::warn!(slider, ?data, "A screen reader set a slider to no number");
}

/// A screen reader's request to a text field that gives no range to select or no text.
pub fn warn_field_request(field: &str, data: impl Debug) {
    tracing::warn!(field, ?data, "A screen reader asked a field for a change it did not give");
}

/// A screen reader's request to select in a text field, which the field leaves as it is.
pub fn debug_selection_skipped(field: &str, why: &str) {
    tracing::debug!(field, why, "A screen reader's selection was not made");
}

/// A person's menu chose an action for a person the library no longer holds.
pub fn warn_person_gone() {
    tracing::warn!("The person disappeared before the action on them");
}

/// A reveal of a release that no tab of the import list has.
pub fn warn_reveal_missing(candidate_key: &[u8]) {
    let release = String::from_utf8_lossy(candidate_key);
    tracing::warn!(%release, "The import list has no such release to reveal");
}

/// A request to reveal the first release still being identified, when none is.
pub fn debug_nothing_to_reveal() {
    tracing::debug!("No release is being identified, so there is none to reveal");
}

/// A choice from a menu whose control left the window, so its action does not run.
pub fn warn_stale_menu_choice(menu: impl Debug) {
    tracing::warn!(?menu, "The control of a menu left the window before its choice ran");
}

/// A request to open something over a window that the window cannot show.
pub fn warn_presentation(detail: &str) {
    tracing::warn!(detail, "Presentation");
}
