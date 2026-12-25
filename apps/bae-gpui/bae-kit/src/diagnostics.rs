//! The GPUI app's nonfatal bug reports.

use std::{
    backtrace::Backtrace,
    fmt::{Debug, Display},
};

use crate::BugReporter;

/// Report a bug to the log at error level, with its stack, and to the crash reporter as a
/// non-fatal event. `local_detail` goes only to the log, and `detail` is what the crash
/// reporter sends off the device.
pub fn report_bug(
    reporter: &dyn BugReporter,
    operation: &str,
    local_detail: impl Display,
    detail: &str,
) {
    let backtrace = Backtrace::force_capture();
    tracing::error!(target: "bae_gpui", operation, detail = %local_detail, %backtrace, "The GPUI app reported a bug");
    reporter.report(operation, detail);
}

/// A retry of the upload queue that core refused.
pub fn error_upload_retry(error: &crate::BridgeError) {
    tracing::error!(target: "bae_gpui", ?error, "upload retry failed");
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

/// A track row that left the table with text that its title field had not sent.
pub fn warn_gone_track_row(row: usize) {
    tracing::warn!(row, "A track row left with text that was not sent");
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

/// The failure of a write that a later choice of the same setting replaced, so nothing shows it.
pub fn warn_replaced_write(operation: &str, error: &crate::BridgeError) {
    tracing::warn!(operation, ?error, "A replaced write failed");
}

/// A failed call whose caller says why on screen.
pub fn error_failed_call(operation: &str, error: &dyn std::fmt::Debug) {
    tracing::error!(operation, ?error, "Operation failed");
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

/// A request to open something over a window that the window cannot show.
pub fn warn_presentation(detail: &str) {
    tracing::warn!(detail, "Presentation");
}
