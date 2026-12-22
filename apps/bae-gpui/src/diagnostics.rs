//! Diagnostics for the desktop process.

use std::{
    backtrace::Backtrace,
    error::Error,
    io::{self, Write},
    sync::{Arc, Mutex},
    time::Duration,
};

use bae_gpui_bae_kit::{
    configure_rust_diagnostics, format_report_stack,
    strings::{LocaleReadError, MessageBugs},
    BridgeDiagnostics, BridgeDiagnosticsConfig, BugReporter, CauseChain, PanicDetails,
};

/// The fields a GPUI bug report may send off the device.
pub struct BugEvent<'a> {
    pub operation: &'a str,
    pub detail: &'a str,
    pub stack: &'a str,
}

pub trait CrashCapture: Send {
    fn capture(&mut self, event: BugEvent<'_>);
    fn close(self: Box<Self>) -> io::Result<()>;
}

/// Reports GPUI bugs to the local log and the process crash reporter.
#[derive(Clone)]
pub struct Reporter(Arc<Mutex<Option<Box<dyn CrashCapture>>>>);

impl Reporter {
    fn capture(&self, event: BugEvent<'_>) {
        let mut capture = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(capture) = capture.as_mut() {
            capture.capture(event);
        }
    }

    fn close(&self) -> io::Result<()> {
        let capture = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take();
        capture.map_or(Ok(()), CrashCapture::close)
    }
}

impl BugReporter for Reporter {
    fn report(&self, operation: &str, detail: &str) {
        let stack = Backtrace::force_capture();
        self.capture(BugEvent { operation, detail, stack: &format_report_stack(&stack) });
    }

    fn report_private(&self, operation: &'static str, _: &str) {
        self.report(operation, "An internal operation failed");
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        let detail = match panic.location {
            Some((file, line, column)) => {
                format!("The operation panicked at {file}:{line}:{column}")
            }
            None => "The operation panicked".to_owned(),
        };
        self.capture(BugEvent { operation, detail: &detail, stack: panic.stack });
    }
}

/// Keeps diagnostics active through application shutdown.
pub struct ProcessDiagnostics {
    bridge: Arc<BridgeDiagnostics>,
    reporter: Reporter,
    capturing: bool,
}

impl ProcessDiagnostics {
    /// Supplies the process diagnostics to the library host.
    pub fn bridge(&self) -> Arc<BridgeDiagnostics> {
        self.bridge.clone()
    }
}

impl Drop for ProcessDiagnostics {
    fn drop(&mut self) {
        if self.capturing {
            if let Err(error) = self.bridge.flush_panics(Duration::from_secs(1)) {
                log_failure("Drain pending panic reports", &error);
            }
        }
        if let Err(error) = self.reporter.close() {
            log_failure("Close crash reporting", &error);
        }
    }
}

/// Install the panic hook after attempting to start native capture.
pub fn start(capture: io::Result<Option<Box<dyn CrashCapture>>>) -> (ProcessDiagnostics, Reporter) {
    let (capture, error) = match capture {
        Ok(capture) => (capture, None),
        Err(error) => (None, Some(error)),
    };
    let capturing = capture.is_some();
    let reporter = Reporter(Arc::new(Mutex::new(capture)));
    let bridge =
        configure_rust_diagnostics(BridgeDiagnosticsConfig::Disabled, Arc::new(reporter.clone()));
    if let Some(error) = error {
        log_failure("Start crash reporting", &error);
    }
    tracing::info!(target: "bae_gpui", "Starting bae");
    (ProcessDiagnostics { bridge, reporter: reporter.clone(), capturing }, reporter)
}

impl Reporter {
    pub(crate) fn message_bugs(&self) -> MessageBugs {
        let reporter = self.clone();
        MessageBugs::new(move |detail| {
            report_app_bug(
                Some(&reporter),
                "Resolve a desktop message",
                detail,
                "The desktop message could not be resolved",
            );
        })
    }
}

pub(crate) fn report_locale(reporter: Option<&Reporter>, error: &LocaleReadError) {
    report_app_bug(
        reporter,
        "Read desktop locale preferences",
        CauseChain(error),
        "The locale preferences could not be read",
    );
}

pub(crate) fn report_font(reporter: Option<&Reporter>, error: &io::Error) {
    report_app_bug(
        reporter,
        "Load bundled fonts",
        CauseChain(error),
        "A bundled font could not be loaded",
    );
}

fn report_app_bug(
    reporter: Option<&Reporter>,
    operation: &'static str,
    local_detail: impl std::fmt::Display,
    detail: &str,
) {
    let backtrace = Backtrace::force_capture();
    tracing::error!(target: "bae_gpui", operation, detail = %local_detail, %backtrace, "The GPUI app reported a bug");
    if let Some(reporter) = reporter {
        reporter.capture(BugEvent { operation, detail, stack: &format_report_stack(&backtrace) });
    }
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
