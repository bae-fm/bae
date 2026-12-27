//! What became of an import that failed.
//!
//! Written the moment the import fails and read back by the per-candidate
//! query, so the pane holds no copy of its own.

use bae_diagnostics::{UiError, UiErrorCategory};
use time::UtcDateTime;

/// The last import of this candidate that failed, as the pane still shows it
/// after a relaunch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFailure {
    pub reason: ImportFailureReason,
    pub failed_at: UtcDateTime,
}

/// Why an import failed: the category that words its line, and the diagnostic
/// detail a surface shows with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFailureReason {
    pub category: UiErrorCategory,
    pub detail: String,
}

impl ImportFailureReason {
    pub fn ui_error(&self) -> UiError {
        UiError::diagnostic(self.category.clone(), &self.detail)
    }
}

impl ImportFailure {
    /// The failure an import's error is recorded as: an import's, or a full
    /// disk's.
    pub fn of(error: &crate::ImportError, failed_at: UtcDateTime) -> Self {
        // The row keeps the failure as text, so its fields end here.
        let UiError::Diagnostic { category, detail, fields: _ } =
            UiError::of(UiErrorCategory::Import, error);
        Self { reason: ImportFailureReason { category, detail }, failed_at }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportFailureReason {
    pub fn error(detail: impl Into<String>) -> Self {
        Self { category: UiErrorCategory::Import, detail: detail.into() }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportFailure {
    pub fn error_only(error: impl Into<String>, failed_at: UtcDateTime) -> Self {
        Self { reason: ImportFailureReason::error(error), failed_at }
    }
}
