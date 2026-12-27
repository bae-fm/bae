use std::{
    cell::Cell,
    fs::File,
    io::{self, Read as _},
    os::{fd::FromRawFd as _, unix::net::UnixDatagram},
    process::{Command, Stdio},
    ptr::null_mut,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};

use bae_gpui_bae_kit::{BridgeDiagnosticsConfig, BridgeError, BridgeErrorCategory};

const CHILD: &str = "BAE_TEST_STARTUP_LOGS";
const STARTUP: &str = "Starting bae";
const APP_DEBUG: &str = "app debug marker";
const DEPENDENCY_DEBUG: &str = "dependency debug marker";

fn log_in_child() -> bool {
    if std::env::var_os(CHILD).is_none() {
        return false;
    }
    bae_gpui_bae_kit::configure_local_logging();
    let _diagnostics = super::start(Ok(None), Ok(BridgeDiagnosticsConfig::Disabled));
    tracing::debug!(target: "bae_gpui", "{APP_DEBUG}");
    tracing::debug!(target: "dependency", "{DEPENDENCY_DEBUG}");
    true
}

fn log_child(test: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("find the app test binary"));
    command.args(["--exact", test, "--nocapture"]).env(CHILD, "1").env_remove("RUST_LOG");
    command
}

fn read_terminal(command: &mut Command) -> String {
    let mut master = -1;
    let mut slave = -1;
    // SAFETY: The descriptor pointers are writable. Use the default terminal
    // parameters and request no device name.
    let opened =
        unsafe { libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut()) };
    assert_eq!(opened, 0, "open a pseudo-terminal: {}", io::Error::last_os_error());
    // SAFETY: Successful openpty transfers two distinct open descriptors.
    let (mut master, slave) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };

    let mut child = command.stdout(Stdio::from(slave)).spawn().expect("run with a terminal");
    // Close the parent's slave descriptor before reading until hangup.
    command.stdout(Stdio::null());
    let mut bytes = Vec::new();
    if let Err(error) = master.read_to_end(&mut bytes) {
        // Linux ends reads from the master with EIO when the slave closes.
        assert_eq!(error.raw_os_error(), Some(libc::EIO));
    }
    assert!(child.wait().expect("wait for the terminal child").success());
    String::from_utf8(bytes).expect("the terminal prints UTF-8")
}

#[test]
fn terminal_logs_follow_stdout_when_it_is_a_terminal() {
    if log_in_child() {
        return;
    }
    let printed = read_terminal(&mut log_child(
        "diagnostics::tests::terminal_logs_follow_stdout_when_it_is_a_terminal",
    ));
    assert_eq!(printed.matches(STARTUP).count(), 1, "{printed}");
    assert_eq!(printed.matches(APP_DEBUG).count(), 1, "{printed}");
    assert!(!printed.contains(DEPENDENCY_DEBUG), "{printed}");
}

#[test]
fn terminal_logs_follow_stdout_when_it_is_a_pipe() {
    if log_in_child() {
        return;
    }
    let output = log_child("diagnostics::tests::terminal_logs_follow_stdout_when_it_is_a_pipe")
        .output()
        .expect("run with a stdout pipe");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let printed = String::from_utf8(output.stdout).expect("the pipe prints UTF-8");
    assert!(!printed.contains(STARTUP), "{printed}");
    assert!(!printed.contains(APP_DEBUG), "{printed}");
}

#[test]
fn startup_panic_reaches_the_terminal_log() {
    const PANIC: &str = "startup panic marker";

    if std::env::var_os(CHILD).is_some() {
        bae_gpui_bae_kit::configure_local_logging();
        let _diagnostics = super::start(Ok(None), Ok(BridgeDiagnosticsConfig::Disabled));
        let result = std::panic::catch_unwind(|| panic!("{PANIC}"));
        assert!(result.is_err());
        return;
    }

    let printed =
        read_terminal(&mut log_child("diagnostics::tests::startup_panic_reaches_the_terminal_log"));
    let panic_message = format!("work outside every catch panicked: {PANIC}");
    assert_eq!(printed.matches(&panic_message).count(), 1, "{printed}");
    assert!(printed.contains("backtrace"), "{printed}");
}

#[test]
fn startup_window_failure_exits_unsuccessfully() {
    const CAUSE: &str = "The window system refused the request";
    if std::env::var_os(CHILD).is_some() {
        bae_gpui_bae_kit::configure_local_logging();
        let _diagnostics = super::start(Ok(None), Ok(BridgeDiagnosticsConfig::Disabled));
        let mut app = gpui::TestApp::new();
        let status = Rc::new(Cell::new(0));
        app.update(|cx| {
            let opening = gpui::Task::ready(Err(io::Error::other(CAUSE).into()));
            crate::launch_window::finish_opening(cx, opening, status.clone()).detach();
        });
        std::process::exit(i32::from(status.get()));
    }

    let output = log_child("diagnostics::tests::startup_window_failure_exits_unsuccessfully")
        .output()
        .expect("run the app with a failing window request");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!("bae could not open its window. {CAUSE}\n")
    );
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the temporary directory serves the journal socket")]
fn startup_reaches_the_linux_journal() {
    if log_in_child() {
        return;
    }
    let run = tempfile::tempdir().expect("create the private run directory");
    let journal = run.path().join("systemd/journal");
    std::fs::create_dir_all(&journal).expect("create the private journal directory");
    let socket =
        UnixDatagram::bind(journal.join("socket")).expect("bind the private journal socket");
    socket.set_nonblocking(true).expect("read queued journal messages");

    let printed = read_terminal(
        Command::new("unshare")
            .args([
                "--user",
                "--map-root-user",
                "--mount",
                "sh",
                "-ec",
                r#"mount --bind "$1" /run; shift; exec "$@""#,
                "sh",
            ])
            .arg(run.path())
            .arg(std::env::current_exe().expect("find the app test binary"))
            .args([
                "--exact",
                "diagnostics::tests::startup_reaches_the_linux_journal",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env_remove("RUST_LOG"),
    );
    assert_eq!(printed.matches(STARTUP).count(), 1, "{printed}");

    let message = b"\nMESSAGE\n\x0c\0\0\0\0\0\0\0Starting bae\n";
    let identifier = b"\nSYSLOG_IDENTIFIER\n\x03\0\0\0\0\0\0\0bae\n";
    let target = b"\nTARGET\n\x08\0\0\0\0\0\0\0bae_gpui\n";
    let mut buffer = [0; 8192];
    loop {
        match socket.recv(&mut buffer) {
            Ok(size) => {
                let fields = &buffer[..size];
                if fields.windows(message.len()).any(|field| field == message) {
                    assert!(fields.windows(identifier.len()).any(|field| field == identifier));
                    assert!(fields.windows(target.len()).any(|field| field == target));
                    break;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                panic!("the private journal received no startup message");
            }
            Err(error) => panic!("read the private journal: {error}"),
        }
    }
}

#[test]
fn crash_initialization_failure_leaves_local_logging_available() {
    const CAUSE: &str = "The test crash handler is missing";
    if std::env::var_os(CHILD).is_some() {
        bae_gpui_bae_kit::configure_local_logging();
        let _diagnostics =
            super::start(Err(io::Error::other(CAUSE)), Ok(BridgeDiagnosticsConfig::Disabled));
        return;
    }

    let printed = read_terminal(&mut log_child(
        "diagnostics::tests::crash_initialization_failure_leaves_local_logging_available",
    ));
    assert_eq!(printed.matches(STARTUP).count(), 1, "{printed}");
    assert_eq!(printed.matches(CAUSE).count(), 1, "{printed}");
}

#[test]
fn every_value_present_makes_the_config() {
    let build = super::CrashBuild::stamped(
        Some("https://key@sentry.example/1"),
        Some("1.2.3"),
        Some("abc1234"),
    )
    .expect("the release set every value");
    assert_eq!(build.dsn, "https://key@sentry.example/1");
    assert_eq!(build.version, "1.2.3");
    assert_eq!(build.commit, "abc1234");
}

#[test]
fn a_missing_value_warns_which() {
    let Err(error) = super::CrashBuild::stamped(None, Some("1.2.3"), None) else {
        panic!("a release with no DSN and no commit left crash reporting on");
    };
    assert_eq!(error.to_string(), "The release did not set BAE_SENTRY_DSN, BAE_GIT_COMMIT");
}

fn datadog() -> super::DatadogStamps<'static> {
    super::DatadogStamps {
        site: Some("datadog.example"),
        client_token: Some("fixture-token"),
        environment: Some("production"),
    }
}

#[test]
fn a_release_of_bae_sends_telemetry() {
    let telemetry = super::telemetry(true, Some(datadog()), Some("0.7"), Some("abc1234"))
        .expect("the release set every value");
    let BridgeDiagnosticsConfig::Enabled { config } = telemetry else {
        panic!("a release of bae sends no telemetry");
    };
    assert_eq!(config.datadog_site, "datadog.example");
    assert_eq!(config.client_token, "fixture-token");
    assert_eq!(config.source, "linux");
    assert_eq!(config.app.service, "bae");
    assert_eq!(config.app.environment, "production");
    assert_eq!(config.app.app_version, "0.7");
    assert_eq!(config.app.edition, "bae");
    assert_eq!(config.app.git_commit, "abc1234");
}

#[test]
fn baeium_and_a_development_build_send_no_telemetry() {
    let baeium = super::telemetry(true, None, Some("0.7"), Some("abc1234"));
    assert!(matches!(baeium, Ok(BridgeDiagnosticsConfig::Disabled)), "{baeium:?}");
    let development = super::telemetry(false, Some(datadog()), None, None);
    assert!(matches!(development, Ok(BridgeDiagnosticsConfig::Disabled)), "{development:?}");
}

#[test]
fn a_release_names_the_telemetry_stamps_it_lacks() {
    let datadog = super::DatadogStamps {
        site: Some("{STABLE_BAE_DATADOG_SITE}"),
        client_token: None,
        environment: Some("production"),
    };
    let Err(error) = super::telemetry(true, Some(datadog), Some("0.7"), Some("abc1234")) else {
        panic!("a release with no Datadog site or token left telemetry on");
    };
    assert_eq!(
        error.to_string(),
        "The release did not set BAE_DATADOG_SITE, BAE_DATADOG_CLIENT_TOKEN"
    );
}

#[test]
fn bug_reports_preserve_operation_and_privacy() {
    use std::{sync::mpsc, thread};

    use bae_gpui_bae_kit::{
        diagnostics::AppBug, BridgeErrorCategory, BridgeErrorField, BugReporter, ErrorFields,
    };

    use super::{BugEvent, CrashCapture};

    const PRIVATE: &str = "/fixture/private.flac?credential=private";
    const BUG: &str = "Read the index";
    const APP: &str = "Resolve a desktop message";
    const DETAIL: &str = "The index entry was invalid";

    #[derive(Debug)]
    struct Sent {
        operation: String,
        detail: String,
        fields: Vec<(String, String)>,
        addresses: Vec<usize>,
    }

    struct Recording(mpsc::Sender<Sent>);
    impl CrashCapture for Recording {
        fn capture(&mut self, event: BugEvent<'_>) {
            self.0
                .send(Sent {
                    operation: event.operation.into(),
                    detail: event.detail.into(),
                    fields: event.fields.iter().map(|(name, value)| (name.into(), value)).collect(),
                    addresses: event.addresses.into(),
                })
                .unwrap();
        }

        fn close(self: Box<Self>) -> io::Result<()> {
            Ok(())
        }
    }

    if std::env::var_os(CHILD).is_none() {
        let printed = read_terminal(&mut log_child(
            "diagnostics::tests::bug_reports_preserve_operation_and_privacy",
        ));
        assert_eq!(printed.matches("The GPUI app reported a bug").count(), 3, "{printed}");
        assert!(printed.contains(PRIVATE), "{printed}");
        return;
    }

    let (send, receive) = mpsc::channel();
    bae_gpui_bae_kit::configure_local_logging();
    let (guard, _, reporter) =
        super::start(Ok(Some(Box::new(Recording(send)))), Ok(BridgeDiagnosticsConfig::Disabled));
    let mut fields = ErrorFields::default();
    fields.set("system_error", &28);
    thread::scope(|threads| {
        threads.spawn(|| reporter.report(BUG, DETAIL, &ErrorFields::default()));
        threads.spawn(|| reporter.report_private("Read the library", PRIVATE, &fields));
    });
    let error = io::Error::other(PRIVATE);
    let bug = AppBug::of_error("The desktop message could not be resolved", &error);
    reporter.bug_reports().report(APP, bug);
    let field =
        |name: &str, value: &str| BridgeErrorField { name: name.into(), value: value.into() };
    let locked = BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: format!("database is locked: {PRIVATE}"),
        fields: vec![field("kind", "bae_store::DbError::Sqlite"), field("sqlite_code", "5")],
    };
    let bug = AppBug::of_error("The row could not be saved", &locked);
    reporter.bug_reports().report("Save a row", bug);
    // The second error of every system says that a file is not there.
    let absent = io::Error::from_raw_os_error(2);
    let bug = AppBug::of_error("The file could not be read", &absent);
    reporter.bug_reports().report("Stat a file", bug);
    assert!(std::panic::catch_unwind(|| panic!("{PRIVATE}")).is_err());
    drop(guard);

    let mut reports: Vec<_> = receive.try_iter().collect();
    assert_eq!(reports.len(), 6, "{reports:?}");
    reports.sort_by(|left, right| left.operation.cmp(&right.operation));
    assert_eq!(reports[0].operation, BUG);
    assert_eq!(reports[0].detail, DETAIL);
    assert_eq!(reports[1].operation, "Read the library");
    let sent = |name: &str, value: &str| (name.to_owned(), value.to_owned());
    assert_eq!(reports[1].fields, [sent("system_error", "28")]);
    assert_eq!(reports[2].operation, APP);
    let type_name = std::any::type_name::<io::Error>();
    assert_eq!(
        reports[2].detail,
        format!("The desktop message could not be resolved ({type_name})")
    );
    assert_eq!(reports[2].fields, [sent("kind", "std::io::ErrorKind::Other")]);
    assert_eq!(reports[3].operation, "Save a row");
    assert_eq!(
        reports[3].fields,
        [sent("kind", "bae_store::DbError::Sqlite"), sent("sqlite_code", "5")]
    );
    assert_eq!(reports[4].operation, "Stat a file");
    assert_eq!(
        reports[4].fields,
        [sent("kind", "std::io::ErrorKind::NotFound"), sent("system_error", "2")]
    );
    assert_eq!(reports[5].operation, "work outside every catch");
    assert!(reports[5].detail.contains("diagnostics_tests.rs:"), "{}", reports[5].detail);
    for Sent { operation, detail, fields, addresses } in reports {
        assert!(!addresses.is_empty(), "{operation}");
        assert!(!operation.contains(PRIVATE));
        assert!(!detail.contains(PRIVATE));
        assert!(fields.iter().all(|(_, value)| !value.contains(PRIVATE)));
    }
}

#[test]
fn crash_close_waits_for_the_active_callback() {
    use std::{
        sync::{mpsc, Mutex},
        thread,
    };

    use super::{BugEvent, CrashCapture, Reporter};

    struct BlockingCapture {
        entered: mpsc::Sender<()>,
        finish: mpsc::Receiver<()>,
        actions: Arc<Mutex<Vec<&'static str>>>,
    }

    impl CrashCapture for BlockingCapture {
        fn capture(&mut self, _: BugEvent<'_>) {
            self.entered.send(()).unwrap();
            self.finish.recv().unwrap();
            self.actions.lock().unwrap().push("capture");
        }

        fn close(self: Box<Self>) -> io::Result<()> {
            self.actions.lock().unwrap().push("close");
            Ok(())
        }
    }

    let (entered, callback_running) = mpsc::channel();
    let (finish, callback_finish) = mpsc::channel();
    let actions = Arc::new(Mutex::new(Vec::new()));
    let reporter = Reporter(Arc::new(Mutex::new(Some(Box::new(BlockingCapture {
        entered,
        finish: callback_finish,
        actions: actions.clone(),
    })))));
    thread::scope(|threads| {
        threads.spawn(|| {
            let fields = &Default::default();
            reporter.capture(BugEvent {
                operation: "Read",
                detail: "Fixture",
                fields,
                addresses: &[],
            })
        });
        callback_running.recv().unwrap();
        assert!(reporter.0.try_lock().is_err());
        let (closing, close_started) = mpsc::channel();
        let reporter = &reporter;
        threads.spawn(move || {
            closing.send(()).unwrap();
            reporter.close().unwrap();
        });
        close_started.recv().unwrap();
        finish.send(()).unwrap();
    });
    let fields = &Default::default();
    reporter.capture(BugEvent {
        operation: "Read",
        detail: "After shutdown",
        fields,
        addresses: &[],
    });
    assert_eq!(*actions.lock().unwrap(), ["capture", "close"]);
}

/// Counts the telemetry flushes a quit asks for, and answers each as `send` says.
struct QuitReports {
    send: fn() -> Result<(), BridgeError>,
    telemetry_flushes: AtomicUsize,
}

impl super::PendingReports for QuitReports {
    fn flush_telemetry(&self) -> Result<(), BridgeError> {
        self.telemetry_flushes.fetch_add(1, Ordering::Relaxed);
        (self.send)()
    }

    fn flush_panics(&self, _: Duration) -> io::Result<()> {
        Ok(())
    }
}

/// A crash reporter's capture that says when it is closed.
struct ClosingCapture(Arc<AtomicBool>);

impl super::CrashCapture for ClosingCapture {
    fn capture(&mut self, _: super::BugEvent<'_>) {}

    fn close(self: Box<Self>) -> io::Result<()> {
        self.0.store(true, Ordering::Relaxed);
        Ok(())
    }
}

/// Quits with `reports` pending, and answers whether the crash reporter was closed.
fn quit_with(reports: Arc<QuitReports>) -> bool {
    let closed = Arc::new(AtomicBool::new(false));
    let reporter = super::Reporter::new(Some(Box::new(ClosingCapture(closed.clone()))));
    super::ProcessDiagnostics { pending: reports, reporter, capturing: true }.finish();
    closed.load(Ordering::Relaxed)
}

#[test]
fn quit_sends_buffered_telemetry() {
    let reports = Arc::new(QuitReports { send: || Ok(()), telemetry_flushes: AtomicUsize::new(0) });
    quit_with(reports.clone());
    assert_eq!(reports.telemetry_flushes.load(Ordering::Relaxed), 1);
}

#[test]
fn quit_goes_on_when_telemetry_stays_unsent() {
    let reports = Arc::new(QuitReports {
        send: || Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "The send failed")),
        telemetry_flushes: AtomicUsize::new(0),
    });
    assert!(quit_with(reports), "the crash reporter closes");
}
