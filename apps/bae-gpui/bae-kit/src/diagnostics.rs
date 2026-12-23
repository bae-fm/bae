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

pub fn warn_file_picker(detail: &str) {
    tracing::warn!(detail, "Desktop file picker");
}

pub fn debug_file_picker(detail: &str) {
    tracing::debug!(detail, "Desktop file picker");
}

/// A request to open something over a window that the window cannot show.
pub fn warn_presentation(detail: &str) {
    tracing::warn!(detail, "Presentation");
}
