//! The GPUI app's nonfatal bug reports.

use std::{backtrace::Backtrace, fmt::Display};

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

/// A read of the save formats that could not be ended.
pub fn warn_save_formats(detail: &str) {
    tracing::warn!(detail, "Save formats");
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

/// An error that the app's error alert already shows or has waiting.
pub fn info_repeated_error(line: &str) {
    tracing::info!(line, "An error alert already says this");
}

/// A request to open something over a window that the window cannot show.
pub fn warn_presentation(detail: &str) {
    tracing::warn!(detail, "Presentation");
}
