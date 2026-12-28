use std::sync::Arc;

use bae_gpui_bae_kit::{diagnostics::BugReports, BugReporter, ErrorFields, PanicDetails};

struct PanickingReporter;

impl BugReporter for PanickingReporter {
    fn report(&self, operation: &str, _: &str, _: &ErrorFields) {
        panic!("A bug was reported: {operation}");
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

/// Bug reports that panic on the first bug, for a test or a shot that expects none.
pub fn panicking_bug_reports() -> BugReports {
    BugReports::new(Arc::new(PanickingReporter))
}
