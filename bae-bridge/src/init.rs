use std::{sync::Arc, time::Duration};

/// The reporter an app's tests read bugs back from.
#[cfg(feature = "recording-bug-reporter")]
pub use bae_diagnostics::RecordingBugReporter;
pub use bae_diagnostics::{stack_addresses, BugReporter, ErrorFields, PanicDetails};
use bae_diagnostics::{
    AppDiagnosticMetadata, DatadogDiagnosticsConfig, Diagnostics, DiagnosticsConfig, PanicReports,
    Screen, TelemetryEvent,
};
pub use bae_util::error_text::CauseChain;
use bae_util::logging::LogSink;
/// The capture an app's tests read log lines back from.
#[cfg(feature = "test-log-capture")]
pub use bae_util::test_logs::capture_warn_logs;

use tracing_subscriber::filter::LevelFilter;

/// The platform's crash reporter, which the app hands in when it builds the
/// telemetry sink. Core calls it for each bug it finds — code that broke its
/// own guarantee — from whatever thread found it, and for each panic in the
/// process, from a thread of its own; the platform records one non-fatal
/// event with the operation, a description that may leave the device and the
/// error's fields.
#[uniffi::export(callback_interface)]
pub trait BridgeBugReporter: Send + Sync {
    /// A bug: `fields` say what kind of failure it was, with no text of the
    /// error's, and are empty when the report has no error to describe.
    fn report(&self, operation: String, detail: String, fields: Vec<BridgeErrorField>);

    /// A panic: `detail` says where it began, and `addresses` are the
    /// instruction addresses of the panicking thread's stack, innermost frame
    /// first, which the crash reporter resolves with the release's symbols.
    fn report_panic(&self, operation: String, detail: String, addresses: Vec<u64>);
}

/// One field of a bug's report: its name and its value as text.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeErrorField {
    pub name: String,
    pub value: String,
}

/// Core's view of the platform's [`BridgeBugReporter`].
struct PlatformBugReporter(Box<dyn BridgeBugReporter>);

impl PlatformBugReporter {
    /// Hand the platform's reporter a report. A throw from it, which uniffi
    /// raises in Rust as a panic, is logged: there is nowhere else to report
    /// it, and a report made from a `Drop` or a teardown must not panic.
    fn tell(&self, operation: &str, report: impl FnOnce(&dyn BridgeBugReporter)) {
        if let Err(failed) = bae_util::task_failure::caught_sync("tell the crash reporter", || {
            report(self.0.as_ref())
        }) {
            tracing::error!(operation, "the platform's crash reporter threw: {failed}");
        }
    }
}

impl BugReporter for PlatformBugReporter {
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields) {
        let fields = fields
            .iter()
            .map(|(name, value)| BridgeErrorField { name: name.to_string(), value })
            .collect();
        self.tell(operation, |platform| {
            platform.report(operation.to_string(), detail.to_string(), fields)
        });
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.tell(operation, |platform| {
            let addresses = panic.addresses.iter().map(|&address| address as u64).collect();
            platform.report_panic(operation.to_string(), panic.upload_description(), addresses)
        });
    }
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeDiagnosticsConfig {
    Disabled,
    Enabled { config: BridgeDatadogDiagnosticsConfig },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeDatadogDiagnosticsConfig {
    pub datadog_site: String,
    pub client_token: String,
    pub source: String,
    pub app: BridgeAppDiagnosticMetadata,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAppDiagnosticMetadata {
    pub service: String,
    pub environment: String,
    pub app_version: String,
    pub edition: String,
    pub git_commit: String,
}

/// The host-emittable subset of the telemetry catalog. Hosts can only report
/// events they own (a screen open); core owns playback/import/sync, so a host
/// can't fabricate those. Mirrors the core catalog across the FFI boundary, the
/// same as every other `Bridge*` type.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeTelemetryEvent {
    ScreenOpened { screen: BridgeScreen },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeScreen {
    Library,
    Settings,
}

/// The app's handle on the process's telemetry sink, built once at startup.
/// Wraps core's `Diagnostics`; it is the one host-facing telemetry object for
/// host events. `BridgeHost` (which `init_app` requires) takes it as a
/// parameter so telemetry is guaranteed set up before anything that could
/// fail, and takes core's sink from it when built.
#[derive(uniffi::Object)]
pub struct BridgeDiagnostics {
    inner: Diagnostics,
    panic_reports: Option<PanicReports>,
    /// The wall clock and the ids it times: made once here, where the
    /// process starts, and handed on to the host and everything it builds.
    clock: coven::ClockRef,
    ids: coven::IdSourceRef,
    /// coven's in-memory storage at each location, in the builds that have
    /// it, which every host built over these diagnostics reaches: made once
    /// here, on the same clock, and handed down.
    #[cfg(feature = "memory-storage")]
    memory_locations: Arc<coven::MemoryLocations>,
}

/// The system wall clock a process runs on, and the UUIDv7 ids that clock
/// times.
fn system_sources() -> (coven::ClockRef, coven::IdSourceRef) {
    let clock: coven::ClockRef = Arc::new(coven::SystemClock);
    let ids = Arc::new(bae_util::time_ordered_ids::TimeOrderedIds::new(clock.clone()));
    (clock, ids)
}

impl BridgeDiagnostics {
    /// Drain the process's panic queue before the platform closes its reporter.
    pub fn flush_panics(&self, timeout: Duration) -> std::io::Result<()> {
        self.panic_reports.as_ref().map_or(Ok(()), |reports| reports.flush(timeout))
    }

    /// Core's sink, which this object carries across to the app: the host the
    /// app builds on it reports through it.
    pub(crate) fn core(&self) -> &Diagnostics {
        &self.inner
    }

    /// The process's clock and id source, which the host takes from the
    /// diagnostics it is built over.
    pub(crate) fn sources(&self) -> (coven::ClockRef, coven::IdSourceRef) {
        (self.clock.clone(), self.ids.clone())
    }

    /// The in-memory storage that every host built over these diagnostics
    /// connects to for each library whose storage it keeps in memory.
    #[cfg(feature = "memory-storage")]
    pub(crate) fn memory_locations(&self) -> Arc<coven::MemoryLocations> {
        self.memory_locations.clone()
    }

    /// The diagnostics a host is built over: the sink `inner`, and what the
    /// process makes once beside it.
    fn over(inner: Diagnostics, clock: coven::ClockRef, ids: coven::IdSourceRef) -> Self {
        Self {
            inner,
            panic_reports: None,
            #[cfg(feature = "memory-storage")]
            memory_locations: Arc::new(coven::MemoryLocations::new(clock.clone())),
            clock,
            ids,
        }
    }

    #[cfg(test)]
    pub(crate) fn noop() -> Arc<Self> {
        let (clock, ids) = system_sources();
        Arc::new(Self::over(Diagnostics::noop(), clock, ids))
    }

    /// A sink that sends nothing and reports each bug to `bugs`.
    #[cfg(test)]
    pub(crate) fn reporting_bugs_to(bugs: Arc<dyn bae_diagnostics::BugReporter>) -> Arc<Self> {
        let (clock, ids) = system_sources();
        Arc::new(Self::over(Diagnostics::noop().reporting_bugs_to(bugs), clock, ids))
    }
}

#[uniffi::export]
impl BridgeDiagnostics {
    /// Ship a host-originated telemetry event. Infallible — telemetry must never
    /// break the host UI; a stopped worker drops the event.
    pub fn event(&self, event: BridgeTelemetryEvent) {
        self.inner.event(event.into_core());
    }
}

#[cfg(any(desktop, target_os = "ios"))]
#[uniffi::export]
impl BridgeDiagnostics {
    /// Send the telemetry still buffered, as a desktop app quits or the iPhone
    /// app goes to the background. Blocks the caller no longer than
    /// [`bae_diagnostics::FLUSH_LIMIT`].
    pub fn flush_telemetry(&self) -> Result<(), bae_bridge_shared::BridgeError> {
        self.inner.flush_blocking(bae_diagnostics::FLUSH_LIMIT).map_err(|error| {
            bae_bridge_shared::BridgeError::internal(format!("diagnostics failed: {error}"))
        })
    }
}

/// Start a native Rust app worker. The process panic hook reports a panic,
/// and the worker's caller ends pending work through `on_panic`.
pub fn spawn_rust_worker(
    name: &'static str,
    run: impl FnOnce() + Send + 'static,
    on_panic: impl FnOnce(String) + Send + 'static,
) -> std::io::Result<()> {
    Diagnostics::noop().spawn_thread_reported(name, run, |bug| on_panic(bug.to_string())).map(drop)
}

/// Build the telemetry sink and install the tracing subscriber. Called once at
/// process start, before `BridgeHost` (which requires the returned handle),
/// so the sink exists for every launch step that could fail. The
/// sink reports the bugs core finds to `bug_reporter`, the platform's crash
/// reporter, and so does the panic hook added here, each panic once, on
/// whatever thread. Local logs go to the platform's native log, and on the
/// desktop also to stdout when it is a terminal.
///
/// Infallible by contract: telemetry setup must never block a launch. Sink
/// construction from an `Enabled` config can fail (incomplete config, worker
/// spawn); that is logged at `error` and the app continues with the no-op sink
/// — the one failure telemetry cannot report about itself, accepted. So is a
/// panic reporting thread that can't start: panics then go unreported, and
/// only std's own hook prints them. Handling it here keeps the bailout in one
/// place instead of a catch-and-retry in every host language.
#[uniffi::export]
pub fn configure_diagnostics(
    config: BridgeDiagnosticsConfig,
    bug_reporter: Box<dyn BridgeBugReporter>,
) -> Arc<BridgeDiagnostics> {
    configure_local_logging();
    configure_rust_diagnostics(config, Arc::new(PlatformBugReporter(bug_reporter)))
}

/// Configure a Rust host after it installs local logging. The reporter can
/// distinguish private detail and receive a panic's stack separately.
pub fn configure_rust_diagnostics(
    config: BridgeDiagnosticsConfig,
    bugs: Arc<dyn BugReporter>,
) -> Arc<BridgeDiagnostics> {
    let (clock, ids) = system_sources();
    let panic_reports = match bae_diagnostics::report_panics(bugs.clone()) {
        Ok(queue) => queue,
        Err(error) => {
            tracing::error!(
                "the panic reporting thread failed to start: {error}; panics go unreported"
            );
            None
        }
    };
    let inner = match Diagnostics::configure(
        config.into_core(),
        clock.clone(),
        ids.clone(),
        bugs.clone(),
    ) {
        Ok(diagnostics) => diagnostics,
        Err(error) => {
            tracing::error!("telemetry init failed: {error}; continuing without telemetry");
            Diagnostics::noop().reporting_bugs_to(bugs)
        }
    };
    Arc::new(BridgeDiagnostics { panic_reports, ..BridgeDiagnostics::over(inner, clock, ids) })
}

mirror_enum! {
    BridgeTelemetryEvent = TelemetryEvent,
    into_core: fn,
    variants: { ScreenOpened { screen: (BridgeScreen) } },
}

mirror_enum! {
    BridgeScreen = Screen,
    into_core: fn,
    variants: { Library, Settings },
}

impl BridgeDiagnosticsConfig {
    fn into_core(self) -> DiagnosticsConfig {
        match self {
            Self::Disabled => DiagnosticsConfig::Disabled,
            Self::Enabled { config } => config.into_core(),
        }
    }
}

impl BridgeDatadogDiagnosticsConfig {
    fn into_core(self) -> DiagnosticsConfig {
        let BridgeDatadogDiagnosticsConfig { datadog_site, client_token, source, app } = self;
        let BridgeAppDiagnosticMetadata { service, environment, app_version, edition, git_commit } =
            app;
        let config = DatadogDiagnosticsConfig {
            datadog_site,
            client_token,
            source,
            app: AppDiagnosticMetadata { service, environment, app_version, edition, git_commit },
        };

        DiagnosticsConfig::Enabled(config)
    }
}

/// Install the platform and terminal sinks before app startup.
pub fn configure_local_logging() {
    configure_logging();
}

/// The terminal sink of the desktop apps: every line printed to stdout, down
/// to debug, when stdout is a terminal — a terminal run is someone watching
/// everything, and `RUST_LOG` quiets it. Launched any other way (Finder, the
/// Dock, a desktop launcher) stdout goes nowhere anyone reads, and there is
/// no sink, so no line is formatted for it. A phone has no terminal; the
/// phones' build on a desktop OS (`bae_phone`) logs to that OS's sinks, this
/// one among them.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn terminal_log_sink() -> Option<LogSink> {
    use std::io::IsTerminal;
    std::io::stdout().is_terminal().then(|| {
        LogSink::new(
            tracing_subscriber::fmt::layer()
                .with_line_number(true)
                .with_target(false)
                .with_file(true),
            LevelFilter::DEBUG,
        )
    })
}

/// The unified log, read back from a Debug build with
/// `log show --last 1h --debug --predicate 'subsystem == "fm.bae.desktop"'`,
/// or followed with
/// `log stream --level debug --predicate 'subsystem == "fm.bae.desktop"'`.
#[cfg(target_os = "macos")]
fn configure_logging() {
    bae_util::logging::install(
        terminal_log_sink()
            .into_iter()
            .chain([LogSink::new(
                tracing_oslog::OsLogger::new("fm.bae.desktop", "default"),
                LevelFilter::DEBUG,
            )])
            .collect(),
    )
}

/// logcat, read with `adb logcat -s bae`.
#[cfg(target_os = "android")]
fn configure_logging() {
    let android_layer = match tracing_android::layer("bae") {
        Ok(layer) => layer,
        Err(error) => {
            // Nowhere structured to report this: logcat is the local sink and
            // building its layer is what failed. Local logs are lost; telemetry
            // (constructed by this function's caller) is unaffected, and launch
            // must not die over it.
            eprintln!("Android tracing layer initialization failed: {error}");
            return;
        }
    };
    bae_util::logging::install(vec![LogSink::new(android_layer, LevelFilter::INFO)])
}

/// The unified log, read back from a Debug build with
/// `log show --last 1h --debug --predicate 'subsystem == "fm.bae.app"'`, or
/// followed with
/// `log stream --level debug --predicate 'subsystem == "fm.bae.app"'`.
#[cfg(target_os = "ios")]
fn configure_logging() {
    bae_util::logging::install(vec![LogSink::new(
        tracing_oslog::OsLogger::new("fm.bae.app", "default"),
        LevelFilter::DEBUG,
    )])
}

#[cfg(target_os = "windows")]
fn configure_logging() {
    // ETW is Windows' unified logging: a TraceLogging provider named
    // "bae-bridge" (GUID derived from the name), captured with
    // `logman start ... -p "*bae-bridge"` — the `log stream` equivalent.
    match tracing_etw::LayerBuilder::new("bae-bridge").build() {
        Ok(etw_layer) => bae_util::logging::install(
            terminal_log_sink()
                .into_iter()
                .chain([LogSink::new(etw_layer, LevelFilter::DEBUG)])
                .collect(),
        ),
        Err(error) => {
            // The terminal, when there is one, is the only sink left to report
            // this in; launch must not die over it.
            bae_util::logging::install(terminal_log_sink().into_iter().collect());
            tracing::error!("ETW tracing layer initialization failed: {error}");
        }
    }
}

/// The systemd journal, read with `journalctl --user -t bae`.
#[cfg(not(any(
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    target_os = "windows",
)))]
fn configure_logging() {
    match tracing_journald::layer() {
        Ok(journald_layer) => bae_util::logging::install(
            terminal_log_sink()
                .into_iter()
                .chain([LogSink::new(
                    journald_layer.with_syslog_identifier("bae".to_string()),
                    LevelFilter::INFO,
                )])
                .collect(),
        ),
        Err(error) => {
            // No journald socket (a system without systemd, or a container):
            // the terminal, when there is one, is the only sink left to report
            // this in; launch must not die over it.
            bae_util::logging::install(terminal_log_sink().into_iter().collect());
            tracing::error!("journald tracing layer initialization failed: {error}");
        }
    }
}

#[cfg(test)]
#[path = "init_tests.rs"]
mod tests;
