//! The GPUI app's nonfatal bug reports.

use crate::BugReporter;

/// Report a bug to the log at error level and to the crash reporter as a non-fatal event.
pub fn report_bug(reporter: &dyn BugReporter, operation: &str, detail: &str) {
    tracing::error!(operation, detail, "The GPUI app reported a bug");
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
