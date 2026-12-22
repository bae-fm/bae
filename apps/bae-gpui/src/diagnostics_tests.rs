use std::{
    cell::Cell,
    fs::File,
    io::{self, Read as _},
    os::{fd::FromRawFd as _, unix::net::UnixDatagram},
    process::{Command, Stdio},
    ptr::null_mut,
    rc::Rc,
};

const CHILD: &str = "BAE_TEST_STARTUP_LOGS";
const STARTUP: &str = "Starting bae";
const APP_DEBUG: &str = "app debug marker";
const DEPENDENCY_DEBUG: &str = "dependency debug marker";

fn log_in_child() -> bool {
    if std::env::var_os(CHILD).is_none() {
        return false;
    }
    let _diagnostics = super::start();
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
        let _diagnostics = super::start();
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
        let _diagnostics = super::start();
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
#[ignore = "requires Linux user and mount namespaces for the private journal socket"]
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
                "--ignored",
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
