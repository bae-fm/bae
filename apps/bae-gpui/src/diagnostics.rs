//! Diagnostics for the desktop process.

use std::{
    backtrace::Backtrace,
    error::Error,
    io::{self, Write},
    sync::Arc,
};

use bae_gpui_bae_kit::{
    configure_diagnostics, BridgeBugReporter, BridgeDiagnostics, BridgeDiagnosticsConfig,
    CauseChain,
};

struct LocalBugReporter;

impl BridgeBugReporter for LocalBugReporter {
    fn report(&self, _operation: String, _detail: String) {
        // Core and the panic hook already log the operation and detail.
    }
}

/// Install the bridge's log sinks before opening the app window.
pub fn start() -> Arc<BridgeDiagnostics> {
    let diagnostics =
        configure_diagnostics(BridgeDiagnosticsConfig::Disabled, Box::new(LocalBugReporter));
    tracing::info!(target: "bae_gpui", "Starting bae");
    diagnostics
}

/// Log a desktop operation's failure with its causes and stack.
pub fn log_failure(operation: &str, error: &(dyn Error + 'static)) {
    let detail = CauseChain(error);
    let backtrace = Backtrace::force_capture();
    tracing::error!(target: "bae_gpui", operation, %detail, %backtrace, "Operation failed");
}

pub(super) fn window_open_failed(error: &(dyn Error + 'static)) {
    log_failure("Open the bae window", error);
    let detail = CauseChain(error).to_string().replace(['\r', '\n'], " ");
    if let Err(error) = writeln!(io::stderr().lock(), "bae could not open its window. {detail}") {
        log_failure("Write the window failure to standard error", &error);
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "diagnostics_tests.rs"]
mod tests;
