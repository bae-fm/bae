use super::*;
use tokio::sync::oneshot;

fn config() -> DatadogDiagnosticsConfig {
    DatadogDiagnosticsConfig {
        datadog_site: "datadoghq.com".to_string(),
        client_token: "client-token".to_string(),
        source: "ios".to_string(),
        app: AppDiagnosticMetadata {
            service: "bae".to_string(),
            environment: "test".to_string(),
            app_version: "1.2.3".to_string(),
            edition: "bae".to_string(),
            git_commit: "abc123".to_string(),
        },
    }
}

fn start() -> std::time::SystemTime {
    bae_util::timestamp::parse_rfc3339("2026-06-20T00:00:00Z")
        .expect("test timestamp parses")
        .into()
}

fn fixed_clock() -> Arc<coven::FixedClock> {
    Arc::new(coven::FixedClock::new(start()))
}

fn clock() -> ClockRef {
    fixed_clock()
}

fn ids() -> IdSourceRef {
    Arc::new(coven::SequentialIds::new())
}

fn event() -> DiagnosticEvent {
    let telemetry =
        TelemetryEvent::PlaybackStarted { source: PlaybackStartSource::Release, track_count: 4 };
    DiagnosticEvent {
        name: telemetry.name().to_string(),
        level: telemetry.level(),
        message: telemetry.name().to_string(),
        timestamp: clock().now().into(),
        device_id: Some("device-abc".to_string()),
        session_id: "session-xyz".to_string(),
        fields: telemetry.fields(),
        app: config().app,
    }
}

fn header_value<'a>(request: &'a DatadogRequest, name: &str) -> &'a str {
    request
        .headers
        .get(name)
        .unwrap_or_else(|| panic!("{name} header is present"))
        .to_str()
        .unwrap_or_else(|e| panic!("{name} header is valid UTF-8: {e}"))
}

#[test]
fn disabled_config_does_not_send_events() {
    assert!(!DiagnosticsConfig::Disabled.sends_events());
}

#[test]
fn enabled_config_requires_every_value() {
    assert!(DiagnosticsConfig::Enabled(config()).sends_events());

    let mut incomplete = config();
    incomplete.client_token = String::new();
    assert!(!DiagnosticsConfig::Enabled(incomplete.clone()).sends_events());
    assert!(matches!(
        Diagnostics::configure(
            DiagnosticsConfig::Enabled(incomplete),
            clock(),
            ids(),
            Arc::new(crate::RecordingBugReporter::default()),
        ),
        Err(DiagnosticsError::IncompleteConfig)
    ));

    let mut whitespace = config();
    whitespace.client_token = "   ".to_string();
    assert!(!DiagnosticsConfig::Enabled(whitespace).sends_events());
}

#[test]
fn enabled_config_normalizes_values_before_sending() {
    let mut config = config();
    config.datadog_site = " datadoghq.com ".to_string();
    config.source = " ios ".to_string();
    config.app.service = " bae ".to_string();

    let normalized = config.normalized();

    assert_eq!(normalized.datadog_site, "datadoghq.com");
    assert_eq!(normalized.source, "ios");
    assert_eq!(normalized.app.service, "bae");
}

#[test]
fn event_serialization_carries_typed_schema_and_app_metadata() {
    let json = serde_json::to_value(event()).expect("event serializes");

    assert_eq!(json["name"], "playback_started");
    // Datadog's reserved severity + display line.
    assert_eq!(json["status"], "info");
    assert_eq!(json["message"], "playback_started");
    // Datadog reads the timestamp as RFC 3339 text in UTC.
    assert_eq!(json["timestamp"], "2026-06-20T00:00:00Z");
    // Correlation keys ship as plain top-level fields, not nested.
    assert_eq!(json["device_id"], "device-abc");
    assert_eq!(json["session_id"], "session-xyz");
    // Numbers ship as JSON numbers, enums as snake_case strings.
    assert_eq!(json["fields"]["track_count"], 4);
    assert!(json["fields"]["track_count"].is_number());
    assert_eq!(json["fields"]["source"], "release");
    // Flattened app metadata.
    assert_eq!(json["service"], "bae");
    assert_eq!(json["env"], "test");
    assert_eq!(json["version"], "1.2.3");
    assert_eq!(json["edition"], "bae");
    assert_eq!(json["git_commit"], "abc123");
}

#[test]
fn no_op_diagnostics_drops_events() {
    // Infallible and silent — nothing to assert but that it doesn't panic.
    Diagnostics::noop().event(TelemetryEvent::AppStarted {});
}

#[test]
fn datadog_request_uses_client_intake_shape() {
    let request = DatadogRequest::build(&config(), &[event()], "request-id".to_string())
        .expect("request builds");

    assert_eq!(
        request.url.as_str(),
        "https://browser-intake-datadoghq.com/api/v2/logs?ddsource=ios"
    );
    assert_eq!(header_value(&request, CONTENT_TYPE.as_str()), "application/json");
    assert_eq!(header_value(&request, "DD-API-KEY"), "client-token");
    assert_eq!(header_value(&request, "DD-EVP-ORIGIN"), "ios");
    assert_eq!(header_value(&request, "DD-REQUEST-ID"), "request-id");
    assert!(request.headers.contains_key("DD-EVP-ORIGIN-VERSION"));
    let body: serde_json::Value =
        serde_json::from_slice(&request.body).expect("request body is JSON");
    assert_eq!(body.as_array().map(Vec::len), Some(1));
}

#[test]
fn retry_decision_retries_transient_failures_only() {
    assert!(should_retry(&DiagnosticsError::Status(StatusCode::INTERNAL_SERVER_ERROR)));
    assert!(should_retry(&DiagnosticsError::Status(StatusCode::TOO_MANY_REQUESTS)));
    assert!(!should_retry(&DiagnosticsError::Status(StatusCode::BAD_REQUEST)));
    assert!(!should_retry(&DiagnosticsError::InvalidSite("bad/site".to_string())));
}

#[test]
fn a_blocking_flush_sends_the_buffered_events() {
    let transport = Arc::new(RecordingTransport::new(vec![Ok(())]));
    // The clock never moves, so the worker's periodic flush never comes due.
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    diagnostics.event(TelemetryEvent::AppStarted {});

    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("flush succeeds");

    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    let body: serde_json::Value =
        serde_json::from_slice(&requests[0].body).expect("request body is JSON");
    assert_eq!(body.as_array().map(Vec::len), Some(1));
    assert_eq!(body[0]["name"], "app_started");
}

#[test]
fn events_carry_device_and_session_ids() {
    let transport = Arc::new(RecordingTransport::new(vec![Ok(())]));
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    // Once enriched, two events from one instance share the session id and
    // carry the device id.
    diagnostics.set_device_id("device-abc".to_string());
    diagnostics.event(TelemetryEvent::AppStarted {});
    diagnostics.event(TelemetryEvent::AppStarted {});
    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("flush succeeds");

    let body: Vec<DiagnosticEvent> = serde_json::from_slice(&transport.requests()[0].body)
        .expect("request body is a diagnostic-event array");
    assert_eq!(body.len(), 2);
    assert_eq!(body[0].device_id.as_deref(), Some("device-abc"));
    assert_eq!(body[1].device_id.as_deref(), Some("device-abc"));
    assert_eq!(body[0].session_id, body[1].session_id);
}

#[test]
fn device_id_enrichment_is_absent_before_and_present_after() {
    let transport = Arc::new(RecordingTransport::new(vec![Ok(()), Ok(())]));
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    // Before enrichment: the field is absent from the wire, not a placeholder.
    diagnostics.event(TelemetryEvent::AppStarted {});
    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("first flush succeeds");
    diagnostics.set_device_id("device-abc".to_string());
    // After enrichment: the field carries the id.
    diagnostics.event(TelemetryEvent::AppStarted {});
    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("second flush succeeds");

    let requests = transport.requests();
    let before: serde_json::Value =
        serde_json::from_slice(&requests[0].body).expect("request body is JSON");
    assert!(before[0].get("device_id").is_none(), "pre-enrichment event omits device_id entirely");
    let after: serde_json::Value =
        serde_json::from_slice(&requests[1].body).expect("request body is JSON");
    assert_eq!(after[0]["device_id"], "device-abc");
}

#[test]
fn second_device_id_set_is_ignored() {
    let transport = Arc::new(RecordingTransport::new(vec![Ok(())]));
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    diagnostics.set_device_id("first".to_string());
    diagnostics.set_device_id("second".to_string());
    diagnostics.event(TelemetryEvent::AppStarted {});
    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("flush succeeds");

    let body: Vec<DiagnosticEvent> = serde_json::from_slice(&transport.requests()[0].body)
        .expect("request body is a diagnostic-event array");
    assert_eq!(body[0].device_id.as_deref(), Some("first"));
}

#[test]
fn no_op_diagnostics_accepts_set_device_id() {
    // Infallible and silent — nothing to assert but that it doesn't panic.
    Diagnostics::noop().set_device_id("device-abc".to_string());
}

#[tokio::test]
async fn distinct_constructions_get_distinct_session_ids() {
    // One shared id source across both constructions: the sequential fake
    // hands each its own value, so the sessions are distinct.
    let ids = ids();
    let first = Diagnostics::with_transport(
        config(),
        clock(),
        ids.clone(),
        Arc::new(RecordingTransport::new(vec![Ok(())])),
        None,
    )
    .expect("diagnostics starts");
    let second = Diagnostics::with_transport(
        config(),
        clock(),
        ids,
        Arc::new(RecordingTransport::new(vec![Ok(())])),
        None,
    )
    .expect("diagnostics starts");

    let DiagnosticsInner::Worker { session_id: first_session, .. } = first.inner.as_ref() else {
        panic!("configured diagnostics runs a worker");
    };
    let DiagnosticsInner::Worker { session_id: second_session, .. } = second.inner.as_ref() else {
        panic!("configured diagnostics runs a worker");
    };
    assert_ne!(first_session, second_session);
}

/// The worker flushes what it buffered once the flush interval passes on
/// its injected clock: the first periodic flush is armed for one interval
/// after it starts, and moving the clock there sends the queued event.
#[tokio::test]
async fn a_buffered_event_is_sent_once_the_flush_interval_passes() {
    use bae_util::test_channels::HANG_GUARD;
    let clock = fixed_clock();
    let transport = Arc::new(RecordingTransport::new(vec![Ok(())]));
    let diagnostics =
        Diagnostics::with_transport(config(), clock.clone(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    let (_, armed) = tokio::time::timeout(HANG_GUARD, clock.sleep_begun_after(0))
        .await
        .expect("the worker arms its periodic flush");
    assert_eq!(armed, FLUSH_INTERVAL);

    diagnostics.event(TelemetryEvent::AppStarted {});
    clock.set(start() + FLUSH_INTERVAL);
    tokio::time::timeout(HANG_GUARD, transport.sent_at_least(1))
        .await
        .expect("the periodic flush sends the event");

    assert_eq!(transport.event_names(), ["app_started"]);
}

/// A clock whose first deadline comes due as it queues an event, after the
/// worker found its queue empty. No later deadline comes due.
struct DueAsAnEventIsQueued {
    first: std::sync::Mutex<Option<oneshot::Receiver<Diagnostics>>>,
}

impl coven::Clock for DueAsAnEventIsQueued {
    fn now(&self) -> std::time::SystemTime {
        start()
    }

    fn elapsed(&self) -> Duration {
        Duration::ZERO
    }

    fn deadline(
        &self,
        _duration: Duration,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
        let first = self.first.lock().expect("the lock is not poisoned").take();
        Box::pin(async move {
            let Some(diagnostics) = first else { return std::future::pending().await };
            diagnostics
                .await
                .expect("the test hands over its diagnostics")
                .event(TelemetryEvent::AppStarted {});
        })
    }

    fn sleep_until(
        &self,
        _at: std::time::SystemTime,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), coven::WallTimerError>> + Send>,
    > {
        Box::pin(std::future::pending())
    }
}

/// An event queued before a periodic flush comes due goes out with it, even
/// when the worker looked at its queue just before the event came.
#[tokio::test]
async fn an_event_queued_as_the_flush_comes_due_goes_out_with_it() {
    use bae_util::test_channels::HANG_GUARD;
    let (hand_over, first) = oneshot::channel();
    let clock = Arc::new(DueAsAnEventIsQueued { first: std::sync::Mutex::new(Some(first)) });
    let transport = Arc::new(RecordingTransport::new(vec![Ok(())]));
    let diagnostics = Diagnostics::with_transport(config(), clock, ids(), transport.clone(), None)
        .expect("diagnostics starts");

    assert!(hand_over.send(diagnostics.clone()).is_ok(), "the worker waits on its first deadline");
    tokio::time::timeout(HANG_GUARD, transport.sent_at_least(1))
        .await
        .expect("the periodic flush sends the event");

    assert_eq!(transport.event_names(), ["app_started"]);
}

/// A send the intake failed for the moment is repeated once the worker's
/// injected clock reaches the retry's wait, and not before.
#[tokio::test]
async fn a_transient_send_failure_is_repeated_after_its_wait_on_the_clock() {
    use bae_util::test_channels::HANG_GUARD;
    let clock = fixed_clock();
    let transport = Arc::new(RecordingTransport::new(vec![
        Err(DiagnosticsError::Status(StatusCode::INTERNAL_SERVER_ERROR)),
        Ok(()),
    ]));
    let diagnostics =
        Diagnostics::with_transport(config(), clock.clone(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    tokio::time::timeout(HANG_GUARD, clock.sleep_begun_after(0))
        .await
        .expect("the worker arms its periodic flush");
    diagnostics.event(TelemetryEvent::AppStarted {});

    let driving = async {
        tokio::time::timeout(HANG_GUARD, transport.sent_at_least(1))
            .await
            .expect("the flush sends the batch");
        let (_, wait_ends) = tokio::time::timeout(HANG_GUARD, clock.sleep_begun_after(1))
            .await
            .expect("the failed send's repeat waits on the worker's clock");
        // RETRY waits a quarter second before each repeat.
        assert_eq!(wait_ends, Duration::from_millis(250));
        assert_eq!(transport.requests().len(), 1, "the send was repeated before its wait");
        clock.set(start() + wait_ends);
    };
    let flushing = diagnostics.clone();
    let flush = diagnostics.blocking("flush", move || flushing.flush_blocking(HANG_GUARD));
    let (flushed, ()) = tokio::join!(flush, driving);

    flushed.expect("the flush runs").expect("the repeated send lands");
    assert_eq!(transport.requests().len(), 2);
}

#[test]
fn failed_flush_keeps_events_buffered_for_later_retry() {
    let transport = Arc::new(RecordingTransport::new(vec![
        Err(DiagnosticsError::Status(StatusCode::BAD_REQUEST)),
        Ok(()),
    ]));
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    diagnostics.event(TelemetryEvent::AppStarted {});

    let flush = || diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD);

    let error = flush().expect_err("the intake refuses the batch");
    assert_eq!(
        error.to_string(),
        "diagnostics events left unsent: 1: \
         diagnostics intake rejected the batch with HTTP 400 Bad Request"
    );
    flush().expect("second flush succeeds");
    assert_eq!(transport.requests().len(), 2);
}

/// More events than two batches carry.
const BUFFERED: usize = 2 * BATCH_SIZE + 20;

/// The sends the intake refused while [`BUFFERED`] events came in: the worker
/// tries one at the event that fills a batch and at each one after it.
const REFUSED_SENDS: usize = BUFFERED - BATCH_SIZE + 1;

/// A sink that buffers [`BUFFERED`] events, because the intake refused each
/// send the worker tried as they came in. The intake answers the later sends
/// with `then`.
fn buffering_after_refused_sends(
    then: Vec<Result<(), DiagnosticsError>>,
) -> (Diagnostics, Arc<RecordingTransport>) {
    let refusals =
        std::iter::repeat_with(|| Err(DiagnosticsError::Status(StatusCode::BAD_REQUEST)))
            .take(REFUSED_SENDS);
    let transport = Arc::new(RecordingTransport::new(refusals.chain(then).collect()));
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), transport.clone(), None)
            .expect("diagnostics starts");
    for _ in 0..BUFFERED {
        diagnostics.event(TelemetryEvent::AppStarted {});
    }
    (diagnostics, transport)
}

/// How many events each send after the refused ones carried.
fn later_batch_sizes(transport: &RecordingTransport) -> Vec<usize> {
    transport.requests()[REFUSED_SENDS..]
        .iter()
        .map(|request| {
            serde_json::from_slice::<Vec<DiagnosticEvent>>(&request.body)
                .expect("request body is a diagnostic-event array")
                .len()
        })
        .collect()
}

#[test]
fn a_blocking_flush_sends_batch_after_batch() {
    let (diagnostics, transport) = buffering_after_refused_sends(Vec::new());

    diagnostics
        .flush_blocking(bae_util::test_channels::HANG_GUARD)
        .expect("each batch is accepted");

    assert_eq!(later_batch_sizes(&transport), [BATCH_SIZE, BATCH_SIZE, 20]);
}

/// The intake accepts the first batch of a flush and refuses the second.
fn second_batch_refused() -> Vec<Result<(), DiagnosticsError>> {
    vec![Ok(()), Err(DiagnosticsError::Status(StatusCode::BAD_REQUEST))]
}

/// What a flush says when [`second_batch_refused`] ends it.
const LEFT_BY_A_REFUSED_BATCH: &str = "diagnostics events left unsent: 70: \
     diagnostics intake rejected the batch with HTTP 400 Bad Request";

#[test]
fn a_blocking_flush_a_refused_send_ends_says_how_many_stay_unsent() {
    let (diagnostics, transport) = buffering_after_refused_sends(second_batch_refused());
    let flush = || diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD);

    let error = flush().expect_err("the second batch is refused");
    assert_eq!(error.to_string(), LEFT_BY_A_REFUSED_BATCH);
    flush().expect("the intake accepts the kept events");

    assert_eq!(later_batch_sizes(&transport), [BATCH_SIZE, BATCH_SIZE, BATCH_SIZE, 20]);
}

/// An intake that answers no send.
struct UnansweringTransport;

#[async_trait::async_trait]
impl DiagnosticsTransport for UnansweringTransport {
    async fn send(&self, _request: DatadogRequest) -> Result<(), DiagnosticsError> {
        std::future::pending().await
    }
}

#[test]
fn a_blocking_flush_that_times_out_says_how_many_stay_unsent() {
    let diagnostics =
        Diagnostics::with_transport(config(), clock(), ids(), Arc::new(UnansweringTransport), None)
            .expect("diagnostics starts");
    for _ in 0..3 {
        diagnostics.event(TelemetryEvent::AppStarted {});
    }

    // The flush can't be answered, so any timeout ends it.
    let error = diagnostics.flush_blocking(Duration::ZERO).expect_err("the flush times out");

    assert_eq!(error.to_string(), "diagnostics events left unsent: 3: diagnostics flush timed out");
}

/// A batch that never reached the intake names the refused connection,
/// which reqwest's own text leaves to a cause below it.
#[tokio::test]
async fn a_transport_failure_names_its_cause() {
    let request = DatadogRequest {
        url: Url::parse("http://127.0.0.1:1/api/v2/logs").expect("the test URL parses"),
        headers: HeaderMap::new(),
        body: Vec::new(),
    };
    let error = DatadogTransport::new()
        .expect("the transport builds")
        .send(request)
        .await
        .expect_err("nothing listens on port 1");
    assert!(matches!(error, DiagnosticsError::Transport(_)), "{error}");
    assert!(error.to_string().contains("tcp connect error"), "{error}");
}

/// The intake is reached under bae's outbound HTTP policy, whose user
/// agent the request carries and whose connect and read timeouts keep a
/// stalled intake from holding the worker.
#[tokio::test]
async fn the_transport_sends_under_baes_http_policy() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("the intake binds");
    let address = listener.local_addr().expect("the intake has an address");
    let intake = bae_util::test_spawn::task(async move {
        let (mut stream, _) = listener.accept().await.expect("the transport connects");
        let mut head = Vec::new();
        let mut chunk = [0u8; 1024];
        while !head.windows(4).any(|window| window == b"\r\n\r\n") {
            let read = stream.read(&mut chunk).await.expect("the intake reads");
            assert!(read > 0, "the transport closed before sending a request");
            head.extend_from_slice(&chunk[..read]);
        }
        stream
            .write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await
            .expect("the intake answers");
        String::from_utf8(head).expect("the request head is text")
    });
    let request = DatadogRequest {
        url: Url::parse(&format!("http://{address}/api/v2/logs")).expect("the URL parses"),
        headers: HeaderMap::new(),
        body: Vec::new(),
    };
    DatadogTransport::new()
        .expect("the transport builds")
        .send(request)
        .await
        .expect("the intake accepts the batch");
    let head = intake.await.expect("the intake finishes").to_lowercase();
    let user_agent = format!("user-agent: {}", bae_util::http::USER_AGENT.to_lowercase());
    assert!(head.contains(&user_agent), "{head}");
}

/// A bug goes to the platform's crash reporter with its operation and full
/// text; a sink without one logs it only.
#[test]
fn a_bug_reaches_the_crash_reporter_the_platform_handed_in() {
    let reporter = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reporter.clone());

    diagnostics.report_bug("read the upload queue", &LocalDetail("the database is locked"));

    assert_eq!(
        reporter.reports(),
        [("read the upload queue".to_string(), "the database is locked".to_string())]
    );
    Diagnostics::noop().report_bug("read the upload queue", &LocalDetail("logged only"));
}

/// A reporter that takes core's `report_private`, as one that uploads what it
/// is told.
#[derive(Default)]
struct UploadedReports(std::sync::Mutex<Vec<UploadedReport>>);

/// What one report would send: its operation, its description, and its
/// fields as names and values.
#[derive(Clone, Debug, PartialEq, Eq)]
struct UploadedReport {
    operation: String,
    detail: String,
    fields: Vec<(&'static str, String)>,
}

impl UploadedReports {
    fn reports(&self) -> Vec<UploadedReport> {
        self.0.lock().expect("uploads mutex poisoned").clone()
    }
}

impl BugReporter for UploadedReports {
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields) {
        self.0.lock().expect("uploads mutex poisoned").push(UploadedReport {
            operation: operation.to_string(),
            detail: detail.to_string(),
            fields: fields.recorded(),
        });
    }

    fn report_panic(&self, _: &str, _: PanicDetails<'_>) {
        unreachable!("`report_bug` reports no panic");
    }
}

/// The fields of the one report that `error` makes, as a reporter for upload
/// gets them.
fn uploaded_fields(error: &dyn TypedError) -> Vec<(&'static str, String)> {
    let reporter = Arc::new(UploadedReports::default());
    Diagnostics::noop().reporting_bugs_to(reporter.clone()).report_bug("operation", error);
    reporter.reports().remove(0).fields
}

/// An error's text can name music paths and credentials, so a reporter that
/// takes core's `report_private` hears a fixed description of the bug, and
/// no field has the text.
#[test]
fn an_errors_text_does_not_reach_a_reporter_for_upload() {
    let reporter = Arc::new(UploadedReports::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reporter.clone());

    diagnostics.report_bug(
        "read the upload queue",
        &std::io::Error::other("/music/private.flac is locked"),
    );

    assert_eq!(
        reporter.reports(),
        [UploadedReport {
            operation: "read the upload queue".to_string(),
            detail: "An internal operation failed".to_string(),
            fields: vec![("kind", "std::io::ErrorKind::Other".to_string())],
        }]
    );
}

/// A write that failed because SQLite answered `code`.
fn sqlite_failed_with(code: i32) -> bae_store::DbError {
    bae_store::DbError::Sqlite(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(code),
        None,
    ))
}

/// A full disk is no bug of bae's: each report function logs `error` and
/// sends nothing.
#[track_caller]
fn assert_sends_no_report(error: &bae_store::DbError) {
    let reporter = Arc::new(UploadedReports::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reporter.clone());

    diagnostics.report_failure("write where playback is", error);
    assert_eq!(reporter.reports(), [], "report_failure");
    diagnostics.report_failure_as("write where playback is", error, &"the row");
    assert_eq!(reporter.reports(), [], "report_failure_as");
    diagnostics.report_bug("write where playback is", error);
    assert_eq!(reporter.reports(), [], "report_bug");
}

fn full_disk() -> std::io::Error {
    std::io::Error::from_raw_os_error(FULL_DISK_SYSTEM_ERROR)
}

#[test]
fn a_full_disk_from_sqlite_sends_no_report() {
    assert_sends_no_report(&sqlite_failed_with(13));
}

#[test]
fn a_full_disk_from_a_file_write_sends_no_report() {
    assert_sends_no_report(&bae_store::DbError::Io(full_disk()));
}

#[test]
fn a_full_disk_below_a_coven_error_sends_no_report() {
    assert_sends_no_report(&bae_store::DbError::Coven(Box::new(coven::CovenError::File(
        coven::FileError::Io {
            operation: "write",
            path: "library".into(),
            source: Box::new(full_disk()),
        },
    ))));
}

#[test]
fn a_refused_row_is_reported() {
    let fields = uploaded_fields(&sqlite_failed_with(2067));
    assert!(fields.contains(&("sqlite_code", "2067".to_string())), "{fields:?}");
}

#[track_caller]
fn assert_a_full_disk_takes_the_place_of(category: UiErrorCategory) {
    let UiError::Diagnostic { category: told, .. } =
        UiError::of(category.clone(), &sqlite_failed_with(13));
    assert_eq!(told, UiErrorCategory::DiskFull);
    assert_eq!(
        CategorizedError::new(category, sqlite_failed_with(13)).category,
        UiErrorCategory::DiskFull
    );
}

#[test]
fn a_full_disk_takes_the_place_of_the_internal_category() {
    assert_a_full_disk_takes_the_place_of(UiErrorCategory::Internal);
}

#[test]
fn a_full_disk_takes_the_place_of_the_database_category() {
    assert_a_full_disk_takes_the_place_of(UiErrorCategory::Database);
}

#[test]
fn a_full_disk_takes_the_place_of_the_import_category() {
    assert_a_full_disk_takes_the_place_of(UiErrorCategory::Import);
}

/// SQLite's code 8 also answers a write on a connection that bae opened to
/// read, which is a bug of bae's, so it is sent.
#[test]
fn a_read_only_disk_is_reported() {
    assert_eq!(
        uploaded_fields(&sqlite_failed_with(8)),
        [
            ("kind", "bae_store::DbError::Sqlite > rusqlite::Error::SqliteFailure".to_string()),
            ("sqlite_code", "8".to_string())
        ]
    );
    let UiError::Diagnostic { category, .. } =
        UiError::of(UiErrorCategory::Database, &sqlite_failed_with(8));
    assert_eq!(category, UiErrorCategory::Database);
}

#[test]
fn coven_saying_the_disk_is_full_is_a_full_disk() {
    let reason = coven::PendingReason::Failed(coven::LocalFailure::DiskFull);
    assert_eq!(pending_reason_category(&reason), UiErrorCategory::DiskFull);
}

#[test]
fn a_report_names_the_error_and_its_causes() {
    let error = bae_store::DbError::Coven(Box::new(coven::CovenError::Database(
        coven::DbError::StoreClosed,
    )));

    assert_eq!(
        uploaded_fields(&error),
        [(
            "kind",
            "bae_store::DbError::Coven > coven::CovenError::Database > coven::DbError::StoreClosed"
                .to_string()
        )]
    );
}

#[test]
fn a_boxed_cause_gives_its_code() {
    let error = coven::StorageError::Caused {
        failure: coven::StorageFailure::File,
        // ENOENT, and ERROR_FILE_NOT_FOUND on Windows.
        source: Box::new(std::io::Error::from_raw_os_error(2)),
    };

    assert_eq!(
        uploaded_fields(&error),
        [
            (
                "kind",
                "coven::StorageError::Caused > coven::StorageFailure::File > \
                 std::io::ErrorKind::NotFound"
                    .to_string()
            ),
            ("system_error", "2".to_string())
        ]
    );
}

#[test]
fn a_bug_that_code_found_gives_its_place() {
    let reporter = Arc::new(UploadedReports::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reporter.clone());

    let bug = coven::task::Bug::new("upload a file", "the queue broke its order");
    let found_on = line!() - 1;
    diagnostics.panicked(bug);

    assert_eq!(
        reporter.reports()[0].fields,
        [
            ("kind", "coven::task::Bug".to_string()),
            ("found_at", format!("{}:{found_on}:15", file!()))
        ]
    );
}

/// A bug coven finds in work nobody waits for reaches the crash reporter
/// the platform handed in, naming the work coven found it in.
#[test]
fn a_bug_coven_reports_reaches_the_crash_reporter() {
    let reporter = Arc::new(RecordingBugReporter::default());
    let sink: coven::task::BugSinkRef =
        Arc::new(Diagnostics::noop().reporting_bugs_to(reporter.clone()));

    sink.report(&coven::task::Bug::new("upload a file", "the queue broke its order"));
    let found_on = line!() - 1;

    assert_eq!(
        reporter.reports(),
        [(
            "upload a file".to_string(),
            format!(
                "upload a file found a bug: the queue broke its order (at {}:{found_on}:18)",
                file!()
            )
        )]
    );
}

/// A failure where nothing should fail is reported as a bug, but one that
/// holds a bug already reported, carried back from a coven call or
/// repeated by coven, is only logged: the crash reporter hears each bug once.
#[test]
fn a_failure_holding_a_reported_bug_is_not_reported_again() {
    let reporter = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reporter.clone());
    let bug = || coven::task::Bug::new("write", "boom");

    diagnostics.report_failure("write the queue", &coven::DbError::Bug(bug()));
    diagnostics.report_failure("write the queue", &coven::DbError::StoreFailed(bug()));
    diagnostics.report_failure("retry uploads", &coven::SyncError::WorkerFailed(bug()));
    assert_eq!(reporter.reports(), Vec::new());

    diagnostics.report_failure("write the queue", &coven::DbError::StatementFailed);
    assert_eq!(reporter.reports().len(), 1);
}

/// A database failure holding a bug, its own or an earlier one the store
/// failed with, is shown as a bug; any other as the database's: busy,
/// damaged or refused.
#[test]
fn a_database_failure_holding_a_bug_shows_as_one() {
    let bug = || coven::task::Bug::new("write", "boom");
    assert_eq!(database_category(&coven::DbError::Bug(bug())), UiErrorCategory::Internal);
    assert_eq!(database_category(&coven::DbError::StoreFailed(bug())), UiErrorCategory::Internal);
    assert_eq!(database_category(&coven::DbError::StatementFailed), UiErrorCategory::Database);
    assert_eq!(database_category(&coven::DbError::ClaimPending), UiErrorCategory::DatabaseBusy);
    assert_eq!(
        database_category(&coven::DbError::DamagedDatabase),
        UiErrorCategory::DatabaseDamaged
    );
}

/// A join signed in with another account than the one its invite shared the
/// folder with is the person's to fix by signing in with the invited one.
#[test]
fn a_join_signed_in_as_the_wrong_account_asks_for_credentials() {
    let wrong = coven::BootstrapError::WrongAccount {
        invited: "dan@example.com".into(),
        signed_in: "ana@example.com".into(),
    };
    assert_eq!(bootstrap_category(&wrong), UiErrorCategory::Credentials);
}

/// A call whose kept sign-in the provider refused, even after its refresh,
/// says the device is signed out of that provider, so the app can offer to
/// sign in to it again; another sign-in failure stays a credentials one.
#[test]
fn a_refused_kept_sign_in_says_which_provider_signed_this_device_out() {
    let refused =
        coven::BootstrapError::OAuth(coven::OAuthError::Reauthorize(coven::CloudProvider::Dropbox));
    assert_eq!(
        bootstrap_category(&refused),
        UiErrorCategory::SignedOut(coven::CloudProvider::Dropbox)
    );
    let cancelled = coven::BootstrapError::OAuth(coven::OAuthError::Cancelled);
    assert_eq!(bootstrap_category(&cancelled), UiErrorCategory::Credentials);
}

/// A binary linked without a build id can't open a store: the app's
/// packaging, which the person can't fix, so creating or joining a library
/// fails as an internal error.
#[test]
fn a_binary_without_a_build_id_fails_creation_and_joining_as_internal() {
    let missing = || coven::CovenError::BuildIdentity(coven::BuildIdentityError::NoIdentifier);
    assert_eq!(
        creation_category(&coven::StoreCreationError::Store(missing())),
        UiErrorCategory::Internal
    );
    assert_eq!(
        bootstrap_category(&coven::BootstrapError::Store(missing())),
        UiErrorCategory::Internal
    );
}

/// An unfinished join or restore whose saved settings can't be read fails the
/// listing of them naming its library, so the app can offer to discard it.
#[test]
fn an_unreadable_unfinished_installation_names_its_library() {
    let store = coven::StoreId("00000000-0000-4000-8000-000000000001".parse().unwrap());
    let unreadable = coven::BootstrapError::Directory(coven::BootstrapDirectoryError::Settings {
        store,
        source: coven::SettingsError::Missing(store),
    });
    assert_eq!(
        bootstrap_category(&unreadable),
        UiErrorCategory::UnfinishedInstallationUnreadable { library_id: store.to_string() }
    );
}

fn refused_file() -> coven::FileError {
    coven::FileError::Io {
        operation: "move installation file",
        path: "store.db".into(),
        source: Box::new(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
    }
}

/// What refuses a file change while a library loads from storage, such as
/// another process holding the file, can go away, so asking again can pass.
fn assert_loading_offers_retry(directory: coven::BootstrapDirectoryError) {
    let category = bootstrap_category(&coven::BootstrapError::Directory(directory));
    assert_eq!(category, UiErrorCategory::Storage(coven::StorageFailure::File));
    assert!(category.retry_can_help());
}

#[test]
fn a_refused_file_while_making_a_library_directory_offers_retry() {
    assert_loading_offers_retry(coven::BootstrapDirectoryError::Create(
        coven::DirectoryCreationError::File(refused_file()),
    ));
}

#[test]
fn a_refused_settings_file_while_making_a_library_directory_offers_retry() {
    assert_loading_offers_retry(coven::BootstrapDirectoryError::Create(
        coven::DirectoryCreationError::Settings(coven::SettingsError::File(refused_file())),
    ));
}

#[test]
fn a_refused_file_whose_rollback_also_fails_offers_retry() {
    assert_loading_offers_retry(coven::BootstrapDirectoryError::Create(
        coven::DirectoryCreationError::Rollback {
            operation: Box::new(coven::DirectoryCreationError::File(refused_file())),
            cleanup: std::io::ErrorKind::PermissionDenied.into(),
        },
    ));
}

#[test]
fn a_refused_file_in_a_library_directory_offers_retry() {
    assert_loading_offers_retry(coven::BootstrapDirectoryError::File(refused_file()));
}

#[test]
fn a_refused_lock_file_offers_retry() {
    assert_loading_offers_retry(coven::BootstrapDirectoryError::Lock(coven::StoreLockError::File(
        refused_file(),
    )));
}

/// A store another handle holds is busy until that handle closes it.
#[test]
fn loading_a_library_another_handle_holds_is_busy() {
    let store = coven::StoreId("00000000-0000-4000-8000-000000000001".parse().unwrap());
    let held = coven::BootstrapError::Directory(coven::BootstrapDirectoryError::Lock(
        coven::StoreLockError::AlreadyOpen(store),
    ));
    assert_eq!(bootstrap_category(&held), UiErrorCategory::DatabaseBusy);
}
