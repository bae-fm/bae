//! The GPUI app's reporter for bugs in the app and core.

pub use bae_bridge::{configure_diagnostics, BridgeDiagnosticsConfig};

pub struct DesktopBugReporter;

impl DesktopBugReporter {
    pub fn report_message(detail: &str) {
        Self::report_bug("resolve desktop message", detail);
    }

    fn report_bug(operation: &str, detail: &str) {
        tracing::error!(operation, detail, "The GPUI app reported a bug");
    }
}

impl bae_bridge::BridgeBugReporter for DesktopBugReporter {
    fn report(&self, operation: String, detail: String) {
        Self::report_bug(&operation, &detail);
    }
}
