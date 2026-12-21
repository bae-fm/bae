use super::{BridgeDiagnosticsConfig, BuildInfo};

#[test]
fn launch_diagnostics_follow_build_and_edition() {
    let full_release = BuildInfo {
        edition: Some("bae"),
        release_kind: Some("production"),
        version: Some("0.42.0"),
        git_commit: Some("abcdef"),
        environment: Some("production"),
        datadog_site: Some("datadoghq.com"),
        client_token: Some("test-token"),
    };

    for source in ["linux", "windows"] {
        let BridgeDiagnosticsConfig::Enabled { config } = full_release
            .diagnostics_config(source)
            .expect("the full release has diagnostics settings")
        else {
            panic!("the full release enables diagnostics on {source}");
        };
        assert_eq!(config.datadog_site, "datadoghq.com");
        assert_eq!(config.client_token, "test-token");
        assert_eq!(config.source, source);
        assert_eq!(config.app.service, "bae");
        assert_eq!(config.app.environment, "production");
        assert_eq!(config.app.app_version, "0.42.0");
        assert_eq!(config.app.edition, "bae");
        assert_eq!(config.app.git_commit, "abcdef");
    }

    let missing_token = BuildInfo { client_token: Some(" "), ..full_release };
    assert_eq!(missing_token.diagnostics_config("linux").unwrap_err(), "BAE_DATADOG_CLIENT_TOKEN");
    assert!(matches!(
        BuildInfo { edition: Some("baeium"), ..full_release }.diagnostics_config("linux"),
        Ok(BridgeDiagnosticsConfig::Disabled)
    ));
    assert!(matches!(
        BuildInfo { release_kind: None, ..full_release }.diagnostics_config("linux"),
        Ok(BridgeDiagnosticsConfig::Disabled)
    ));
}

#[cfg(target_os = "linux")]
#[test]
fn terminal_logs_follow_stdout() {
    use std::{
        fs::File,
        io::Read as _,
        os::fd::FromRawFd as _,
        process::{Command, Stdio},
        ptr::null_mut,
    };

    const CHILD: &str = "BAE_TEST_TERMINAL_LOGS";
    const TEST: &str = "diagnostics::tests::terminal_logs_follow_stdout";
    const APP_LINE: &str = "app debug marker";
    const DEPENDENCY_LINE: &str = "dependency debug marker";

    if std::env::var_os(CHILD).is_some() {
        let _diagnostics = bae_gpui_bae_kit::configure_diagnostics(
            BridgeDiagnosticsConfig::Disabled,
            Box::new(super::LocalBugReporter),
        );
        tracing::debug!(target: "bae_gpui", "{APP_LINE}");
        tracing::debug!(target: "dependency", "{DEPENDENCY_LINE}");
        return;
    }

    let child = || {
        let mut command = Command::new(std::env::current_exe().expect("find the app test binary"));
        command.args(["--exact", TEST, "--nocapture"]).env(CHILD, "1").env_remove("RUST_LOG");
        command
    };

    let mut master = -1;
    let mut slave = -1;
    // SAFETY: The descriptor pointers are writable. Use the default terminal
    // parameters and request no device name.
    let opened =
        unsafe { libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut()) };
    assert_eq!(opened, 0, "open a pseudo-terminal: {}", std::io::Error::last_os_error());
    // SAFETY: Successful openpty transfers two distinct open descriptors.
    let (mut master, slave) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };

    let mut terminal_child =
        child().stdout(Stdio::from(slave)).spawn().expect("run with a terminal");
    let mut bytes = Vec::new();
    if let Err(error) = master.read_to_end(&mut bytes) {
        // Linux ends a read from the master with EIO after the slave closes.
        assert_eq!(error.raw_os_error(), Some(libc::EIO));
    }
    assert!(terminal_child.wait().expect("wait for the terminal child").success());
    let printed = String::from_utf8(bytes).expect("the terminal prints UTF-8");
    assert_eq!(printed.matches(APP_LINE).count(), 1, "{printed}");
    assert!(!printed.contains(DEPENDENCY_LINE), "{printed}");

    let piped = child().output().expect("run with a stdout pipe");
    assert!(piped.status.success(), "the child with a stdout pipe completes");
    let printed = String::from_utf8(piped.stdout).expect("the pipe prints UTF-8");
    assert!(!printed.contains(APP_LINE), "{printed}");
    assert!(!printed.contains(DEPENDENCY_LINE), "{printed}");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires Linux user and mount namespaces for the private journal socket"]
#[expect(clippy::disallowed_methods, reason = "the temporary directory serves the journal socket")]
fn startup_reaches_the_linux_journal() {
    use std::{io, os::unix::net::UnixDatagram, process::Command};

    const CHILD: &str = "BAE_TEST_JOURNAL_STARTUP";
    const TEST: &str = "diagnostics::tests::startup_reaches_the_linux_journal";

    if std::env::var_os(CHILD).is_some() {
        let _diagnostics = bae_gpui_bae_kit::configure_diagnostics(
            BridgeDiagnosticsConfig::Disabled,
            Box::new(super::LocalBugReporter),
        );
        super::log_startup(None);
        return;
    }

    let journal = tempfile::tempdir().expect("create the private journal directory");
    let socket =
        UnixDatagram::bind(journal.path().join("socket")).expect("bind the private journal socket");
    socket.set_nonblocking(true).expect("read queued journal messages");

    let output = Command::new("unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "sh",
            "-ec",
            r#"mount --bind "$1" /run/systemd/journal; shift; exec "$@""#,
            "sh",
        ])
        .arg(journal.path())
        .arg(std::env::current_exe().expect("find the app test binary"))
        .args(["--exact", TEST, "--ignored", "--nocapture"])
        .env(CHILD, "1")
        .env_remove("RUST_LOG")
        .output()
        .expect("run the logging child with a private journal");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    // The bridge's journal layer sends length-encoded native journal fields.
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
