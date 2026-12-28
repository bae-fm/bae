//! Diagnostics for the desktop process.

use std::{
    backtrace::Backtrace,
    error::Error,
    io::{self, Write},
    sync::{Arc, Mutex},
    time::Duration,
};

use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, OpenFailure},
    configure_rust_diagnostics,
    diagnostics::{AppBug, BugReports},
    stack_addresses,
    strings::{LocaleReadError, MessageBugs},
    BridgeAppDiagnosticMetadata, BridgeDatadogDiagnosticsConfig, BridgeDiagnostics,
    BridgeDiagnosticsConfig, BridgeError, BridgeOpenError, BugReporter, CauseChain, ErrorFields,
    PanicDetails,
};

use crate::{instance::Edition, release_stamps};

/// What a GPUI bug report may send off the device.
pub struct BugEvent<'a> {
    pub operation: &'a str,
    pub detail: &'a str,
    /// What kind of failure core found, with no text of its error's.
    pub fields: &'a ErrorFields,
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
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields) {
        self.capture(BugEvent { operation, detail, fields, addresses: &stack_addresses() });
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        let detail = panic.upload_description();
        let fields = &ErrorFields::default();
        self.capture(BugEvent { operation, detail: &detail, fields, addresses: panic.addresses });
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
    /// What the app's own code reports its bugs to.
    pub(crate) fn bug_reports(&self) -> BugReports {
        BugReports::new(Arc::new(self.clone()))
    }

    pub(crate) fn message_bugs(&self) -> MessageBugs {
        let bugs = self.bug_reports();
        MessageBugs::new(move |bug| bugs.report("Resolve a desktop message", bug))
    }
}

pub(crate) fn report_locale(reporter: &Reporter, error: &LocaleReadError) {
    let bug = AppBug::of_error("The locale preferences could not be read", error);
    reporter.bug_reports().report("Read desktop locale preferences", bug);
}

pub(crate) fn report_font(reporter: &Reporter, error: &io::Error) {
    let bug = AppBug::of_error("A bundled font could not be loaded", error);
    reporter.bug_reports().report("Load bundled fonts", bug);
}

/// Log a desktop operation's failure with its causes and stack. A library's silent error, its
/// own or a failed open's, is no failure, and this logs it at debug level.
pub fn log_failure(operation: &str, error: &(dyn Error + 'static)) {
    let library_error = error
        .downcast_ref::<BridgeError>()
        .or_else(|| error.downcast_ref::<BridgeOpenError>().map(OpenFailure::error));
    if let Some(silent) = library_error.filter(|error| error.is_silent()) {
        silent.log_failure(operation);
        return;
    }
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
