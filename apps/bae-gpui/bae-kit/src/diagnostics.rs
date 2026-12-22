//! The GPUI app's nonfatal bug reports.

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
