//! The GPUI app's nonfatal bug reports.

use crate::strings::LocaleReadError;

pub fn report_message(detail: &str) {
    report_bug("resolve desktop message", detail);
}

pub fn report_locale(error: &LocaleReadError) {
    report_bug("read desktop locale preferences", &error.to_string());
}

fn report_bug(operation: &str, detail: &str) {
    tracing::error!(target: "bae_gpui", operation, detail, "The GPUI app reported a bug");
}
