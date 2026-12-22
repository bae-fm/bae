//! The GPUI app's nonfatal bug reports.

use std::{backtrace::Backtrace, error::Error, fmt::Display};

use crate::{strings::LocaleReadError, CauseChain};

pub fn report_message(detail: &str) {
    report_bug("resolve desktop message", detail);
}

pub fn report_locale(error: &LocaleReadError) {
    report_error("Read desktop locale preferences", error);
}

pub fn report_error(operation: &str, error: &(dyn Error + 'static)) {
    report_bug(operation, CauseChain(error));
}

fn report_bug(operation: &str, detail: impl Display) {
    let backtrace = Backtrace::force_capture();
    tracing::error!(target: "bae_gpui", operation, %detail, %backtrace, "The GPUI app reported a bug");
}

pub fn warn_file_picker(detail: &str) {
    tracing::warn!(detail, "Desktop file picker");
}

pub fn debug_file_picker(detail: &str) {
    tracing::debug!(detail, "Desktop file picker");
}
