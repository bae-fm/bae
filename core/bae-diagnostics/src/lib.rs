//! Shipped telemetry is a closed, typed catalog — never free text.
//!
//! Everything that leaves the device is a [`TelemetryEvent`] (see
//! `telemetry.rs`): a declared name, level, and typed fields, serialized to a
//! [`DiagnosticEvent`] and batched to Datadog by the worker here. Field values
//! go through [`TelemetryValue`], which `String`/`&str` don't implement, so
//! free text, names, paths, and externally-resolvable ids can't enter the
//! payload by construction. There is no scrubbing pass and no allowlist because
//! there is nothing untyped to scrub.
//!
//! Local `tracing` (the platform's native log, plus the terminal on the
//! desktop) and the host platform logs keep the full, unredacted detail for
//! debugging; they are no longer forwarded here.
//! Crash reporting stays in the platform apps (native crash capture and symbol
//! upload are platform-specific). A bug core finds — code that broke its own
//! guarantee — goes to the platform's crash reporter through the
//! [`BugReporter`] the platform hands in: it is a report for whoever fixes the
//! bug, not telemetry. A panic, on any thread, goes there once, from the panic
//! hook ([`report_panics`]). An error's or a panic's own text can name music
//! paths, tag values and credentials, so it stays in the local log, and the
//! crash reporter is told a description that may leave the device and, for an
//! error, its [`ErrorFields`].
//!
//! The transport posts to the client intake endpoint Datadog's browser, iOS, and
//! Android SDKs use (`browser-intake-.../api/v2/logs`) with a client token —
//! a public intake credential for end-user apps. `DD_API_KEY` is never shipped in
//! bae. baeium configures no-op crash reporting and no-op diagnostics.

mod background;
mod dependency_errors;
mod error_category;
mod owned_tasks;
mod panic_reports;
mod resized_image;
mod telemetry;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_panic;
mod typed_error;
mod ui_error;

pub use background::{lock_or_crash, ReportedTask, ReportedThread, Unfinished};
pub use error_category::{
    bootstrap_category, cloud_unlock_category, creation_category, database_category,
    deletion_category, device_only_category, file_read_category, key_category,
    pending_reason_category, storage_category, storage_error_category, storage_setup_category,
    store_list_category, sync_category, use_access_key_category,
};
pub use owned_tasks::{OwnedTasks, TasksClosed, TrackedRunError};
pub use panic_reports::{report_panics, stack_addresses, PanicReports};
pub use resized_image::ResizeError;
pub use telemetry::*;
#[cfg(any(test, feature = "test-utils"))]
pub use typed_error::FULL_DISK_SYSTEM_ERROR;
pub use typed_error::{ByCause, ErrorFields, ErrorKind, LocalDetail, TypedError};
pub use ui_error::{
    category_column, category_of, CategorizedError, GroupingBlockReason, LookupFailure, UiError,
    UiErrorCategory, UiErrorClass,
};

use std::{
    collections::VecDeque,
    fmt,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::RecvTimeoutError,
        Arc,
    },
    time::Duration,
};

use coven::{ClockRef, IdSourceRef};
use reqwest::{
    header::{HeaderMap, HeaderValue, CONTENT_TYPE},
    StatusCode, Url,
};
use serde::{Deserialize, Serialize};
use time::UtcDateTime;
use tokio::sync::mpsc;

use bae_util::retry::retry_with_backoff_if;

const BATCH_SIZE: usize = 50;
const MAX_BUFFERED_EVENTS: usize = 1_000;
const FLUSH_INTERVAL: Duration = Duration::from_secs(2);
/// How long an app that quits or goes to the background waits for its
/// buffered events to go out. An offline device must not be kept waiting.
pub const FLUSH_LIMIT: Duration = Duration::from_secs(1);
/// Three tries, a quarter second apart: a batch that fails all three stays
/// buffered for the next flush, so a send doesn't wait out a busy server.
const RETRY: bae_util::retry::RetryPolicy =
    bae_util::retry::RetryPolicy::flat(3, Duration::from_millis(250));
const DATADOG_ORIGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticsConfig {
    Disabled,
    Enabled(DatadogDiagnosticsConfig),
}

impl DiagnosticsConfig {
    #[cfg(any(test, feature = "test-utils"))]
    pub fn sends_events(&self) -> bool {
        matches!(self, Self::Enabled(config) if config.is_complete())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatadogDiagnosticsConfig {
    pub datadog_site: String,
    pub client_token: String,
    pub source: String,
    pub app: AppDiagnosticMetadata,
}

impl DatadogDiagnosticsConfig {
    fn is_complete(&self) -> bool {
        self.required_values().iter().all(|value| !value.trim().is_empty())
    }

    fn normalized(self) -> Self {
        Self {
            datadog_site: self.datadog_site.trim().to_string(),
            client_token: self.client_token.trim().to_string(),
            source: self.source.trim().to_string(),
            app: AppDiagnosticMetadata {
                service: self.app.service.trim().to_string(),
                environment: self.app.environment.trim().to_string(),
                app_version: self.app.app_version.trim().to_string(),
                edition: self.app.edition.trim().to_string(),
                git_commit: self.app.git_commit.trim().to_string(),
            },
        }
    }

    fn required_values(&self) -> [&str; 8] {
        [
            &self.datadog_site,
            &self.client_token,
            &self.source,
            &self.app.service,
            &self.app.environment,
            &self.app.app_version,
            &self.app.edition,
            &self.app.git_commit,
        ]
    }

    fn intake_url(&self) -> Result<Url, DiagnosticsError> {
        validate_datadog_site(&self.datadog_site)?;
        let mut url =
            Url::parse(&format!("https://browser-intake-{}/api/v2/logs", self.datadog_site))
                .map_err(|source| DiagnosticsError::InvalidUrl {
                    site: self.datadog_site.clone(),
                    detail: source.to_string(),
                })?;
        url.query_pairs_mut().append_pair("ddsource", &self.source);
        Ok(url)
    }
}

/// The wire shape of one shipped event. `name` is the telemetry event's declared
/// name; `fields` are its typed values recorded as JSON. `message` duplicates
/// `name` as Datadog's display line, and `level` maps to Datadog's reserved
/// `status` severity attribute. The app metadata is flattened in alongside.
///
/// `device_id` and `session_id` are the correlation keys for reconstructing one
/// user's event stream: `device_id` is stable across launches (config mints it
/// on first run) and arrives as a set-once enrichment shortly after startup, so
/// events emitted before it lands omit the field (serialized away) rather than
/// carry a placeholder. `session_id` is fresh per `Diagnostics` construction
/// (per launch). Both are locally-minted random ids that resolve to nothing
/// outside this library — they identify a stream, not a real-world entity — so
/// they live here on core's own event, never on the host-built
/// `AppDiagnosticMetadata`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticEvent {
    pub name: String,
    #[serde(rename = "status")]
    pub level: DiagnosticLevel,
    pub message: String,
    #[serde(with = "bae_util::timestamp::rfc3339_z")]
    pub timestamp: UtcDateTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    pub session_id: String,
    pub fields: serde_json::Map<String, serde_json::Value>,
    #[serde(flatten)]
    pub app: AppDiagnosticMetadata,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppDiagnosticMetadata {
    pub service: String,
    #[serde(rename = "env")]
    pub environment: String,
    #[serde(rename = "version")]
    pub app_version: String,
    pub edition: String,
    pub git_commit: String,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticLevel {
    Info,
    Warn,
    Error,
}

/// The platform's crash reporter, as core reports a bug to it: one non-fatal
/// event naming the operation that broke, with the fields of its error.
pub trait BugReporter: Send + Sync {
    /// Report a bug with a `detail` that may leave the device and `fields`,
    /// which have no text of the error's.
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields);

    /// A bug whose text is for this device alone, so the reporter is told a
    /// fixed description in its place, with the error's `fields`.
    fn report_private(&self, operation: &'static str, _local_detail: &str, fields: &ErrorFields) {
        self.report(operation, "An internal operation failed", fields);
    }

    /// A panic, with the location and stack that the hook captured on the
    /// panicking thread. A reporter that uploads sends
    /// [`PanicDetails::upload_description`], not the panic's own text.
    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>);
}

/// A panic's local message and the fields a reporter can send separately.
pub struct PanicDetails<'a> {
    pub local_detail: &'a str,
    pub location: Option<(&'a str, u32, u32)>,
    /// The panicking thread's stack as text, with the names this process can
    /// give its frames.
    pub stack: &'a str,
    /// The instruction addresses of the same stack ([`stack_addresses`]).
    pub addresses: &'a [usize],
}

impl PanicDetails<'_> {
    /// The description of the panic that may leave the device: where it
    /// began.
    pub fn upload_description(&self) -> String {
        match self.location {
            Some((file, line, column)) => {
                format!("The operation panicked at {file}:{line}:{column}")
            }
            None => "The operation panicked".to_owned(),
        }
    }
}

#[derive(Clone)]
pub struct Diagnostics {
    inner: Arc<DiagnosticsInner>,
    /// Where bugs go beside the log. `None` for the sink a test or preview
    /// builds, which logs them only.
    bugs: Option<Arc<dyn BugReporter>>,
}

impl fmt::Debug for Diagnostics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Diagnostics").finish_non_exhaustive()
    }
}

enum DiagnosticsInner {
    Noop,
    Worker {
        tx: mpsc::UnboundedSender<WorkerMessage>,
        app: AppDiagnosticMetadata,
        clock: ClockRef,
        /// Minted once, here, per construction — one value for this launch.
        session_id: String,
        /// How many of the events handed to the worker the intake hasn't
        /// accepted and the full buffer hasn't dropped, which a flush that
        /// leaves events behind reports.
        unsent: Arc<AtomicUsize>,
    },
}

impl Diagnostics {
    pub fn noop() -> Self {
        Self { inner: Arc::new(DiagnosticsInner::Noop), bugs: None }
    }

    /// The sink `config` describes, reporting bugs to `bugs` as well as the
    /// log.
    pub fn configure(
        config: DiagnosticsConfig,
        clock: ClockRef,
        ids: IdSourceRef,
        bugs: Arc<dyn BugReporter>,
    ) -> Result<Self, DiagnosticsError> {
        let DiagnosticsConfig::Enabled(config) = config else {
            return Ok(Self::noop().reporting_bugs_to(bugs));
        };
        if !config.is_complete() {
            return Err(DiagnosticsError::IncompleteConfig);
        }
        let config = config.normalized();
        let transport = DatadogTransport::new()?;
        Self::with_transport(config, clock, ids, Arc::new(transport), Some(bugs))
    }

    /// A sink shipping its events to `transport`, which keeps them, for a test
    /// asserting which events an operation sent. Bugs go to the log alone.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn recording_to(
        config: DatadogDiagnosticsConfig,
        clock: ClockRef,
        ids: IdSourceRef,
        transport: Arc<RecordingTransport>,
    ) -> Result<Self, DiagnosticsError> {
        Self::with_transport(config, clock, ids, transport, None)
    }

    /// A sink shipping its events through `transport` from a worker thread of
    /// its own, reporting bugs to `bugs` (when there is a reporter) as well
    /// as the log. A panic in the worker is reported there: crash reporting
    /// does not go through the worker. Telemetry then stops for the session.
    pub(crate) fn with_transport(
        config: DatadogDiagnosticsConfig,
        clock: ClockRef,
        ids: IdSourceRef,
        transport: Arc<dyn DiagnosticsTransport>,
        bugs: Option<Arc<dyn BugReporter>>,
    ) -> Result<Self, DiagnosticsError> {
        let (tx, rx) = mpsc::unbounded_channel();
        let app = config.app.clone();
        // One session id per construction (per launch), minted from the same
        // injected id source the worker uses for request ids.
        let session_id = ids.new_id().to_string();
        let unsent = Arc::new(AtomicUsize::new(0));
        let worker =
            DiagnosticsWorker::new(config, clock.clone(), ids, transport, rx, unsent.clone());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(DiagnosticsError::BuildRuntime)?;
        let inner = DiagnosticsInner::Worker { tx, app, clock, session_id, unsent };
        let diagnostics = Self { inner: Arc::new(inner), bugs };
        // Never joined: the worker runs for the life of the process. After a
        // panic, events are dropped with a log line saying the worker stopped.
        diagnostics
            .spawn_thread_reported(
                "bae-diagnostics",
                move || runtime.block_on(worker.run()),
                |_| {},
            )
            .map_err(DiagnosticsError::SpawnWorker)?;
        Ok(diagnostics)
    }

    /// This sink, reporting the bugs core finds to `bugs` as well as the log.
    pub fn reporting_bugs_to(self, bugs: Arc<dyn BugReporter>) -> Self {
        Self { bugs: Some(bugs), ..self }
    }

    /// Report a bug — code that broke its own guarantee — to the log at error
    /// level and to the platform's crash reporter as a non-fatal event. The
    /// operation names what broke; `error` is logged in full, causes and all,
    /// and the reporter gets its fields, with its text for this device alone
    /// ([`BugReporter::report_private`]). A full disk is no bug: it is logged
    /// and the reporter hears nothing of it.
    pub fn report_bug(&self, operation: &'static str, error: &dyn TypedError) {
        self.report_bug_logged_as(operation, &error, &ErrorFields::of(error));
    }

    /// [`Self::report_bug`] for a bug whose log says `logged`, more than the
    /// error's own text, and whose report has `fields`.
    pub fn report_bug_logged_as(
        &self,
        operation: &'static str,
        logged: &dyn fmt::Display,
        fields: &ErrorFields,
    ) {
        if fields.is_full_disk() {
            tracing::error!(operation, "the disk is full: {logged}");
            return;
        }
        tracing::error!(operation, "bug: {logged}");
        if let Some(bugs) = &self.bugs {
            bugs.report_private(operation, &logged.to_string(), fields);
        }
    }

    /// Report `error`, which `operation` failed with where nothing should
    /// fail, as a bug, unless it holds a bug that has reached the crash
    /// reporter already (`ReportedBug`): that one is only logged, so the
    /// reporter hears each bug once. A full disk is only logged too.
    pub fn report_failure<E>(&self, operation: &'static str, error: &E)
    where
        E: std::error::Error + bae_util::task_failure::ReportedBug + TypedError + 'static,
    {
        self.report_failure_as(operation, error, &bae_util::error_text::CauseChain(error));
    }

    /// [`Self::report_failure`] for a failure told as `detail`, such as one
    /// named beside the failure that led to it.
    pub fn report_failure_as<E>(
        &self,
        operation: &'static str,
        failure: &E,
        detail: &dyn fmt::Display,
    ) where
        E: bae_util::task_failure::ReportedBug + TypedError + ?Sized,
    {
        match failure.reported_bug() {
            Some(_) => tracing::error!(operation, "failed on a bug reported already: {detail}"),
            None => self.report_bug_logged_as(operation, detail, &ErrorFields::of(failure)),
        }
    }

    /// Enrich every subsequent event with the stable per-device id, set once
    /// shortly after startup (bootstrap loads the config that mints it). Delivered
    /// as a worker message so the worker — the sole owner of the id — serializes
    /// it with the event stream: events already enqueued keep the absent field,
    /// events after it carry the id. A second call is ignored (a library switch
    /// re-runs bootstrap with the same process-global id). The no-op sink drops
    /// it silently.
    pub fn set_device_id(&self, device_id: String) {
        let DiagnosticsInner::Worker { tx, .. } = self.inner.as_ref() else {
            return;
        };
        if tx.send(WorkerMessage::SetDeviceId(device_id)).is_err() {
            tracing::debug!("diagnostics device id dropped: worker stopped");
        }
    }

    /// Ship one telemetry event. Infallible from the caller's view — telemetry
    /// must never break playback/import/sync. A send failure means the worker
    /// stopped (normal at shutdown); that is logged at `debug` and the event is
    /// dropped, the same logged bail-out the old tracing layer used.
    pub fn event(&self, event: TelemetryEvent) {
        let DiagnosticsInner::Worker { tx, app, clock, session_id, unsent } = self.inner.as_ref()
        else {
            return;
        };
        let diagnostic = DiagnosticEvent {
            name: event.name().to_string(),
            level: event.level(),
            message: event.name().to_string(),
            timestamp: time::UtcDateTime::from(clock.now()),
            // The worker stamps the device id when it has one (set-once
            // enrichment); an event enqueued before that ships without it.
            device_id: None,
            session_id: session_id.clone(),
            fields: event.fields(),
            app: app.clone(),
        };
        // Counted before the worker can take it, so the worker never counts
        // out an event this hasn't counted in.
        unsent.fetch_add(1, Ordering::Relaxed);
        if tx.send(WorkerMessage::Event(diagnostic)).is_err() {
            tracing::debug!("diagnostics event dropped: worker stopped");
        }
    }

    /// Send what is buffered, batch after batch, until none is left or a send
    /// fails. Blocks the caller no longer than `timeout`.
    #[expect(
        clippy::map_err_ignore,
        reason = "a closed worker channel says only that the worker stopped"
    )]
    pub fn flush_blocking(&self, timeout: Duration) -> Result<(), DiagnosticsError> {
        let DiagnosticsInner::Worker { tx, unsent, .. } = self.inner.as_ref() else {
            return Ok(());
        };
        let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
        tx.send(WorkerMessage::Flush(reply_tx)).map_err(|_| DiagnosticsError::WorkerStopped)?;
        match reply_rx.recv_timeout(timeout) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => {
                Err(DiagnosticsError::unsent(unsent, DiagnosticsError::FlushTimedOut))
            }
            Err(RecvTimeoutError::Disconnected) => Err(DiagnosticsError::WorkerStopped),
        }
    }
}

/// Where the worker answers a flush's caller with its result.
type FlushReply = std::sync::mpsc::SyncSender<Result<(), DiagnosticsError>>;

enum WorkerMessage {
    Event(DiagnosticEvent),
    SetDeviceId(String),
    Flush(FlushReply),
}

struct DiagnosticsWorker {
    config: DatadogDiagnosticsConfig,
    /// What the periodic flush and the wait before a send is repeated pass
    /// on: the injected clock, which a test moves by hand.
    clock: ClockRef,
    ids: IdSourceRef,
    transport: Arc<dyn DiagnosticsTransport>,
    rx: mpsc::UnboundedReceiver<WorkerMessage>,
    buffered: VecDeque<DiagnosticEvent>,
    /// The stable per-device id, absent until `set_device_id` enriches it. The
    /// worker stamps it onto each event as the event arrives.
    device_id: Option<String>,
    /// [`DiagnosticsInner::Worker`]'s count, which the worker lowers as the
    /// intake accepts events and as the full buffer drops them.
    unsent: Arc<AtomicUsize>,
}

impl DiagnosticsWorker {
    fn new(
        config: DatadogDiagnosticsConfig,
        clock: ClockRef,
        ids: IdSourceRef,
        transport: Arc<dyn DiagnosticsTransport>,
        rx: mpsc::UnboundedReceiver<WorkerMessage>,
        unsent: Arc<AtomicUsize>,
    ) -> Self {
        let buffered = VecDeque::new();
        Self { config, clock, ids, transport, rx, buffered, device_id: None, unsent }
    }

    async fn run(mut self) {
        // The first periodic flush is one interval after the worker starts,
        // and each next one an interval after the last, on the injected
        // clock. Messages queued when a periodic flush comes due are taken
        // before it, so the flush sends a queued event and never takes the
        // transport answer an explicit flush was owed.
        let mut next_flush = self.clock.deadline(FLUSH_INTERVAL);
        loop {
            tokio::select! {
                Some(message) = self.rx.recv() => self.take(message).await,
                () = &mut next_flush => {
                    while let Ok(message) = self.rx.try_recv() {
                        self.take(message).await;
                    }
                    self.record_flush_result().await;
                    next_flush = self.clock.deadline(FLUSH_INTERVAL);
                }
                else => break,
            }
        }
    }

    async fn take(&mut self, message: WorkerMessage) {
        match message {
            WorkerMessage::Event(mut event) => {
                event.device_id = self.device_id.clone();
                self.push(event);
                if self.buffered.len() >= BATCH_SIZE {
                    self.record_flush_result().await;
                }
            }
            WorkerMessage::SetDeviceId(device_id) => {
                if self.device_id.is_some() {
                    tracing::debug!("diagnostics device id already set; ignoring repeat");
                } else {
                    self.device_id = Some(device_id);
                }
            }
            WorkerMessage::Flush(reply) => {
                let result = self.flush_all().await;
                if reply.send(result).is_err() {
                    tracing::debug!("diagnostics flush receiver dropped");
                }
            }
        }
    }

    fn push(&mut self, event: DiagnosticEvent) {
        if self.buffered.len() == MAX_BUFFERED_EVENTS {
            self.buffered.pop_front();
            self.unsent.fetch_sub(1, Ordering::Relaxed);
        }
        self.buffered.push_back(event);
    }

    /// Send batch after batch until none is buffered or a send fails.
    async fn flush_all(&mut self) -> Result<(), DiagnosticsError> {
        while !self.buffered.is_empty() {
            if let Err(error) = self.flush_batch().await {
                return Err(DiagnosticsError::unsent(&self.unsent, error));
            }
        }
        Ok(())
    }

    async fn record_flush_result(&mut self) {
        if let Err(error) = self.flush_batch().await {
            // The batch stays buffered for the next flush; the cause says
            // whether the intake, the network or the batch itself refused it.
            tracing::warn!("diagnostics flush failed: {error}");
        }
    }

    /// Send the oldest batch, if any event is buffered.
    async fn flush_batch(&mut self) -> Result<(), DiagnosticsError> {
        if self.buffered.is_empty() {
            return Ok(());
        }

        let batch_len = self.buffered.len().min(BATCH_SIZE);
        let batch: Vec<_> = self.buffered.drain(..batch_len).collect();
        let request =
            match DatadogRequest::build(&self.config, &batch, self.ids.new_id().to_string()) {
                Ok(request) => request,
                Err(e) => {
                    self.restore_front(batch);
                    return Err(e);
                }
            };

        match send_with_retry(self.clock.as_ref(), self.transport.as_ref(), request).await {
            Ok(()) => {
                self.unsent.fetch_sub(batch.len(), Ordering::Relaxed);
                Ok(())
            }
            Err(e) => {
                self.restore_front(batch);
                Err(e)
            }
        }
    }

    fn restore_front(&mut self, mut batch: Vec<DiagnosticEvent>) {
        while let Some(event) = batch.pop() {
            self.buffered.push_front(event);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatadogRequest {
    pub url: Url,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

impl DatadogRequest {
    pub fn build(
        config: &DatadogDiagnosticsConfig,
        events: &[DiagnosticEvent],
        request_id: String,
    ) -> Result<Self, DiagnosticsError> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        insert_str_header(&mut headers, "DD-API-KEY", &config.client_token)?;
        insert_str_header(&mut headers, "DD-EVP-ORIGIN", &config.source)?;
        headers.insert("DD-EVP-ORIGIN-VERSION", HeaderValue::from_static(DATADOG_ORIGIN_VERSION));
        insert_str_header(&mut headers, "DD-REQUEST-ID", &request_id)?;

        Ok(Self {
            url: config.intake_url()?,
            headers,
            body: serde_json::to_vec(events).map_err(DiagnosticsError::Serialize)?,
        })
    }
}

fn insert_str_header(
    headers: &mut HeaderMap,
    name: &'static str,
    value: &str,
) -> Result<(), DiagnosticsError> {
    headers.insert(name, HeaderValue::from_str(value).map_err(DiagnosticsError::InvalidHeader)?);
    Ok(())
}

#[derive(thiserror::Error)]
pub enum DiagnosticsError {
    #[error("diagnostics worker failed to start")]
    SpawnWorker(#[source] std::io::Error),
    #[error("diagnostics runtime failed to start")]
    BuildRuntime(#[source] std::io::Error),
    #[error("diagnostics HTTP client failed to build: {}", bae_util::error_text::CauseChain(.0))]
    BuildClient(#[source] reqwest::Error),
    #[error("diagnostics config is missing required Datadog fields")]
    IncompleteConfig,
    #[error("diagnostics worker stopped")]
    WorkerStopped,
    #[error("diagnostics Datadog site is invalid: {0}")]
    InvalidSite(String),
    #[error("diagnostics Datadog URL is invalid for site {site}: {detail}")]
    InvalidUrl { site: String, detail: String },
    #[error("diagnostics HTTP header is invalid")]
    InvalidHeader(#[source] reqwest::header::InvalidHeaderValue),
    #[error("diagnostic event serialization failed")]
    Serialize(#[source] serde_json::Error),
    #[error("diagnostics transport failed: {}", bae_util::error_text::CauseChain(.0))]
    Transport(#[source] reqwest::Error),
    #[error("diagnostics intake rejected the batch with HTTP {0}")]
    Status(StatusCode),
    #[error("diagnostics flush timed out")]
    FlushTimedOut,
    /// A flush ended before the intake accepted every event. `cause` is part
    /// of the text and no `source`, so a cause chain prints it once.
    #[error(
        "diagnostics events left unsent: {count}: {}",
        bae_util::error_text::CauseChain(.cause.as_ref())
    )]
    Unsent { count: usize, cause: Box<DiagnosticsError> },
}

impl DiagnosticsError {
    fn unsent(count: &AtomicUsize, cause: Self) -> Self {
        Self::Unsent { count: count.load(Ordering::Relaxed), cause: Box::new(cause) }
    }
}

impl fmt::Debug for DiagnosticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        bae_util::error_text::debug_as_text(f, "DiagnosticsError", self)
    }
}

#[async_trait::async_trait]
pub trait DiagnosticsTransport: Send + Sync {
    async fn send(&self, request: DatadogRequest) -> Result<(), DiagnosticsError>;
}

#[derive(Debug)]
pub struct DatadogTransport {
    client: reqwest::Client,
}

impl DatadogTransport {
    /// A transport under bae's outbound HTTP policy. It keeps its own client
    /// rather than sharing the app's `Http`: it is built at launch, before
    /// that exists, and runs on the diagnostics worker's own runtime.
    fn new() -> Result<Self, DiagnosticsError> {
        Ok(Self {
            client: bae_util::http::client_builder()
                .build()
                .map_err(DiagnosticsError::BuildClient)?,
        })
    }
}

#[async_trait::async_trait]
impl DiagnosticsTransport for DatadogTransport {
    async fn send(&self, request: DatadogRequest) -> Result<(), DiagnosticsError> {
        let response = self
            .client
            .post(request.url)
            .headers(request.headers)
            .body(request.body)
            .send()
            .await
            .map_err(DiagnosticsError::Transport)?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(DiagnosticsError::Status(response.status()))
        }
    }
}

async fn send_with_retry(
    clock: &dyn coven::Clock,
    transport: &dyn DiagnosticsTransport,
    request: DatadogRequest,
) -> Result<(), DiagnosticsError> {
    // The transport hands back a status and not the response's headers, so
    // a repeat here always takes the flat wait.
    let repeat = |error: &DiagnosticsError| {
        if should_retry(error) {
            bae_util::retry::Repeat::AfterBackoff
        } else {
            bae_util::retry::Repeat::Never
        }
    };
    retry_with_backoff_if(clock, RETRY, "diagnostics send", repeat, || {
        transport.send(request.clone())
    })
    .await
}

pub fn should_retry(error: &DiagnosticsError) -> bool {
    match error {
        DiagnosticsError::Transport(_) => true,
        DiagnosticsError::Status(status) => bae_util::retry::is_transient_status(*status),
        DiagnosticsError::SpawnWorker(_)
        | DiagnosticsError::BuildRuntime(_)
        | DiagnosticsError::BuildClient(_)
        | DiagnosticsError::IncompleteConfig
        | DiagnosticsError::WorkerStopped
        | DiagnosticsError::InvalidSite(_)
        | DiagnosticsError::InvalidUrl { .. }
        | DiagnosticsError::InvalidHeader(_)
        | DiagnosticsError::Serialize(_)
        | DiagnosticsError::FlushTimedOut
        | DiagnosticsError::Unsent { .. } => false,
    }
}

fn validate_datadog_site(site: &str) -> Result<(), DiagnosticsError> {
    let valid = !site.is_empty()
        && site.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        && site.contains('.');
    if valid {
        Ok(())
    } else {
        Err(DiagnosticsError::InvalidSite(site.to_string()))
    }
}

/// A bug reporter that keeps every report, with the full text of an error and
/// its fields, for a test asserting that a broken guarantee reached the crash
/// reporter.
#[cfg(any(test, feature = "recording-bug-reporter"))]
#[derive(Default)]
pub struct RecordingBugReporter {
    reports: std::sync::Mutex<Vec<(String, String, ErrorFields)>>,
}

#[cfg(any(test, feature = "recording-bug-reporter"))]
impl RecordingBugReporter {
    /// Every `(operation, detail)` reported so far, in order.
    pub fn reports(&self) -> Vec<(String, String)> {
        let reports = self.reports.lock().expect("bug reports mutex poisoned");
        reports.iter().map(|(operation, detail, _)| (operation.clone(), detail.clone())).collect()
    }

    /// The fields of each report in [`Self::reports`], in the same order.
    pub fn report_fields(&self) -> Vec<ErrorFields> {
        let reports = self.reports.lock().expect("bug reports mutex poisoned");
        reports.iter().map(|(_, _, fields)| fields.clone()).collect()
    }
}

#[cfg(any(test, feature = "recording-bug-reporter"))]
impl BugReporter for RecordingBugReporter {
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields) {
        self.reports.lock().expect("bug reports mutex poisoned").push((
            operation.to_string(),
            detail.to_string(),
            fields.clone(),
        ));
    }

    fn report_private(&self, operation: &'static str, detail: &str, fields: &ErrorFields) {
        self.report(operation, detail, fields);
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

/// A report that [`HeardBugReports`] heard.
#[cfg(any(test, feature = "test-utils"))]
struct HeardReport {
    operation: String,
    detail: String,
    /// The addresses of a panic's stack, and `None` for another bug.
    addresses: Option<Vec<usize>>,
}

/// A bug reporter a test waits on for its next report: for a test whose bug
/// is reported after the call it made returned, by work its caller stopped
/// waiting for.
#[cfg(any(test, feature = "test-utils"))]
pub struct HeardBugReports {
    heard: std::sync::Mutex<VecDeque<HeardReport>>,
    /// Told of each report as it is heard.
    notice: tokio::sync::Notify,
}

#[cfg(any(test, feature = "test-utils"))]
impl HeardBugReports {
    /// A reporter that has heard nothing.
    pub fn new() -> Self {
        Self { heard: std::sync::Mutex::new(VecDeque::new()), notice: tokio::sync::Notify::new() }
    }

    /// Whether every report heard so far has been taken.
    pub fn all_taken(&self) -> bool {
        self.heard.lock().expect("bug reports mutex poisoned").is_empty()
    }

    /// Wait for the first report not yet taken whose detail holds `text`,
    /// and take it, leaving the rest: for a test that shares the reporter
    /// with the tests running beside it, as the panic hook's is.
    async fn next_report_about(&self, text: &str) -> HeardReport {
        loop {
            let notified = self.notice.notified();
            {
                let mut heard = self.heard.lock().expect("bug reports mutex poisoned");
                if let Some(at) = heard.iter().position(|report| report.detail.contains(text)) {
                    return heard.remove(at).expect("the position is in the queue");
                }
            }
            notified.await;
        }
    }

    fn hear(&self, operation: &str, detail: String, addresses: Option<Vec<usize>>) {
        self.heard.lock().expect("bug reports mutex poisoned").push_back(HeardReport {
            operation: operation.to_string(),
            detail,
            addresses,
        });
        self.notice.notify_waiters();
    }

    /// Whether a report not yet taken holds `text` in its detail.
    pub fn holds_about(&self, text: &str) -> bool {
        self.heard
            .lock()
            .expect("bug reports mutex poisoned")
            .iter()
            .any(|report| report.detail.contains(text))
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl BugReporter for HeardBugReports {
    fn report(&self, operation: &str, detail: &str, _fields: &ErrorFields) {
        self.hear(operation, detail.to_string(), None);
    }

    fn report_private(&self, operation: &'static str, detail: &str, fields: &ErrorFields) {
        self.report(operation, detail, fields);
    }

    /// Hears the panic's message and stack, which a test tells panics apart by.
    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        let text = format!("{}\n\n{}", panic.local_detail, panic.stack);
        self.hear(operation, text, Some(panic.addresses.to_vec()));
    }
}

/// A transport that records the requests it's handed and replays a fixed queue
/// of outcomes (defaulting to success once the queue drains). Shared by the
/// diagnostics worker tests and the service-level emission tests, which assert
/// the typed events reach the wire.
#[cfg(any(test, feature = "test-utils"))]
pub struct RecordingTransport {
    requests: std::sync::Mutex<Vec<DatadogRequest>>,
    outcomes: std::sync::Mutex<VecDeque<Result<(), DiagnosticsError>>>,
    /// How many requests it has recorded, for a test waiting on a send.
    sent: tokio::sync::watch::Sender<usize>,
}

#[cfg(any(test, feature = "test-utils"))]
impl RecordingTransport {
    pub fn new(outcomes: Vec<Result<(), DiagnosticsError>>) -> Self {
        Self {
            requests: std::sync::Mutex::new(Vec::new()),
            outcomes: std::sync::Mutex::new(outcomes.into()),
            sent: tokio::sync::watch::Sender::new(0),
        }
    }

    /// Wait until at least `count` requests have been recorded.
    pub fn sent_at_least(&self, count: usize) -> impl std::future::Future<Output = ()> + use<> {
        let mut sent = self.sent.subscribe();
        async move {
            sent.wait_for(|sent| *sent >= count).await.expect("the transport is kept");
        }
    }

    pub fn requests(&self) -> Vec<DatadogRequest> {
        self.requests.lock().expect("requests mutex is available").clone()
    }

    /// Every event across every recorded request body, in send order.
    pub fn events(&self) -> Vec<DiagnosticEvent> {
        self.requests()
            .iter()
            .flat_map(|request| {
                serde_json::from_slice::<Vec<DiagnosticEvent>>(&request.body)
                    .expect("recorded request body is a diagnostic-event array")
            })
            .collect()
    }

    /// Every event name across every recorded request body, in send order.
    pub fn event_names(&self) -> Vec<String> {
        self.events().into_iter().map(|event| event.name).collect()
    }
}

#[cfg(any(test, feature = "test-utils"))]
#[async_trait::async_trait]
impl DiagnosticsTransport for RecordingTransport {
    async fn send(&self, request: DatadogRequest) -> Result<(), DiagnosticsError> {
        self.requests.lock().expect("requests mutex is available").push(request);
        self.sent.send_modify(|sent| *sent += 1);
        self.outcomes.lock().expect("outcomes mutex is available").pop_front().unwrap_or(Ok(()))
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
