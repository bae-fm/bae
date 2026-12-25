//! Diagnostics for the desktop process.

use std::{
    backtrace::Backtrace,
    error::Error,
    io::{self, Write},
    sync::{Arc, Mutex},
    time::Duration,
};

use bae_gpui_bae_kit::{
    configure_rust_diagnostics,
    diagnostics::report_bug,
    stack_addresses,
    strings::{LocaleReadError, MessageBugs},
    BridgeAppDiagnosticMetadata, BridgeDatadogDiagnosticsConfig, BridgeDiagnostics,
    BridgeDiagnosticsConfig, BridgeError, BugReporter, CauseChain, PanicDetails,
};

use crate::{instance::Edition, release_stamps};

/// The fields a GPUI bug report may send off the device.
pub struct BugEvent<'a> {
    pub operation: &'a str,
    pub detail: &'a str,
    /// The instruction addresses of the original stack, innermost first.
    pub addresses: &'a [usize],
}

/// What a release stamps into the program for crash reporting.
pub struct CrashBuild<'a> {
    pub dsn: &'a str,
    pub version: &'a str,
    pub commit: &'a str,
}

impl<'a> CrashBuild<'a> {
    /// The stamped values, or an error that names each value the release did not set.
    pub fn stamped(
        dsn: Option<&'a str>,
        version: Option<&'a str>,
        commit: Option<&'a str>,
    ) -> io::Result<Self> {
        let [dsn, version, commit] = release_stamps::require([
            ("BAE_SENTRY_DSN", dsn),
            ("BAE_VERSION", version),
            ("BAE_GIT_COMMIT", commit),
        ])?;
        Ok(Self { dsn, version, commit })
    }
}

/// The Datadog settings a release stamps into the program for telemetry.
pub struct DatadogStamps<'a> {
    pub site: Option<&'a str>,
    pub client_token: Option<&'a str>,
    pub environment: Option<&'a str>,
}

/// The telemetry this program sends. A release of bae sends it where its stamps say, and gives
/// an error that names each value the release did not set. A development build sends none, and
/// neither does baeium, whose program has no Datadog settings.
pub fn telemetry(
    release: bool,
    datadog: Option<DatadogStamps<'_>>,
    version: Option<&str>,
    commit: Option<&str>,
) -> io::Result<BridgeDiagnosticsConfig> {
    let (true, Some(datadog)) = (release, datadog) else {
        return Ok(BridgeDiagnosticsConfig::Disabled);
    };
    let [site, client_token, environment, version, commit] = release_stamps::require([
        ("BAE_DATADOG_SITE", datadog.site),
        ("BAE_DATADOG_CLIENT_TOKEN", datadog.client_token),
        ("BAE_ENVIRONMENT", datadog.environment),
        ("BAE_VERSION", version),
        ("BAE_GIT_COMMIT", commit),
    ])?;
    Ok(BridgeDiagnosticsConfig::Enabled {
        config: BridgeDatadogDiagnosticsConfig {
            datadog_site: site.to_owned(),
            client_token: client_token.to_owned(),
            source: std::env::consts::OS.to_owned(),
            app: BridgeAppDiagnosticMetadata {
                service: "bae".to_owned(),
                environment: environment.to_owned(),
                app_version: version.to_owned(),
                edition: Edition::Bae.name().to_owned(),
                git_commit: commit.to_owned(),
            },
        },
    })
}

pub trait CrashCapture: Send {
    fn capture(&mut self, event: BugEvent<'_>);
    fn close(self: Box<Self>) -> io::Result<()>;
}

/// Reports GPUI bugs to the local log and the process crash reporter.
#[derive(Clone)]
pub struct Reporter(Arc<Mutex<Option<Box<dyn CrashCapture>>>>);

impl Reporter {
    pub(crate) fn new(capture: Option<Box<dyn CrashCapture>>) -> Self {
        Self(Arc::new(Mutex::new(capture)))
    }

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
        self.capture(BugEvent { operation, detail, addresses: &stack_addresses() });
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
        self.capture(BugEvent { operation, detail: &detail, addresses: panic.addresses });
    }
}

/// What sends the telemetry and the panic reports that the process still has at quit.
trait PendingReports {
    fn flush_telemetry(&self) -> Result<(), BridgeError>;
    fn flush_panics(&self, timeout: Duration) -> io::Result<()>;
}

impl PendingReports for BridgeDiagnostics {
    fn flush_telemetry(&self) -> Result<(), BridgeError> {
        BridgeDiagnostics::flush_telemetry(self)
    }

    fn flush_panics(&self, timeout: Duration) -> io::Result<()> {
        BridgeDiagnostics::flush_panics(self, timeout)
    }
}

/// Keeps diagnostics active through application shutdown.
pub struct ProcessDiagnostics {
    pending: Arc<dyn PendingReports>,
    reporter: Reporter,
    capturing: bool,
}

impl ProcessDiagnostics {
    /// Flush and close diagnostics before the installer starts.
    pub fn finish(self) {
        drop(self);
    }
}

impl Drop for ProcessDiagnostics {
    fn drop(&mut self) {
        if let Err(error) = self.pending.flush_telemetry() {
            log_failure("Send pending telemetry", &error);
        }
        if self.capturing {
            if let Err(error) = self.pending.flush_panics(Duration::from_secs(1)) {
                log_failure("Drain pending panic reports", &error);
            }
        }
        if let Err(error) = self.reporter.close() {
            log_failure("Close crash reporting", &error);
        }
    }
}

/// Install the panic hook and the telemetry sink after attempting to start native capture.
pub fn start(
    capture: io::Result<Option<Box<dyn CrashCapture>>>,
    telemetry: io::Result<BridgeDiagnosticsConfig>,
) -> (ProcessDiagnostics, Arc<BridgeDiagnostics>, Reporter) {
    let (capture, error) = match capture {
        Ok(capture) => (capture, None),
        Err(error) => (None, Some(error)),
    };
    let (telemetry, telemetry_error) = match telemetry {
        Ok(telemetry) => (telemetry, None),
        Err(error) => (BridgeDiagnosticsConfig::Disabled, Some(error)),
    };
    let capturing = capture.is_some();
    let reporter = Reporter::new(capture);
    let bridge = configure_rust_diagnostics(telemetry, Arc::new(reporter.clone()));
    if let Some(error) = error {
        log_failure("Start crash reporting", &error);
    }
    if let Some(error) = telemetry_error {
        log_failure("Start telemetry", &error);
    }
    tracing::info!(target: "bae_gpui", "Starting bae");
    let guard =
        ProcessDiagnostics { pending: bridge.clone(), reporter: reporter.clone(), capturing };
    (guard, bridge, reporter)
}

impl Reporter {
    pub(crate) fn message_bugs(&self) -> MessageBugs {
        let reporter = self.clone();
        MessageBugs::new(move |detail| {
            report_bug(
                &reporter,
                "Resolve a desktop message",
                detail,
                "The desktop message could not be resolved",
            );
        })
    }
}

pub(crate) fn report_locale(reporter: &Reporter, error: &LocaleReadError) {
    report_bug(
        reporter,
        "Read desktop locale preferences",
        CauseChain(error),
        "The locale preferences could not be read",
    );
}

pub(crate) fn report_font(reporter: &Reporter, error: &io::Error) {
    report_bug(
        reporter,
        "Load bundled fonts",
        CauseChain(error),
        "A bundled font could not be loaded",
    );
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
