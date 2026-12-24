use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};

use super::*;
use crate::instance::protocol::read_greeting;

struct PlayerProcess {
    child: Child,
    events: Receiver<String>,
}

impl PlayerProcess {
    #[expect(clippy::disallowed_methods, reason = "the reader ends when its test subprocess exits")]
    fn spawn(home: &Path, name: &str) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "instance::tests::player_process", "--nocapture"])
            .env("BAE_TEST_INSTANCE_HOME", home)
            .env("BAE_TEST_INSTANCE_ARGUMENT", name)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (sender, events) = mpsc::channel();
        drop(thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let line = line.unwrap();
                if let Some(event) = line.strip_prefix("instance:") {
                    if sender.send(event.to_owned()).is_err() {
                        return;
                    }
                }
            }
        }));
        Self { child, events }
    }

    fn event(&self) -> String {
        self.events.recv_timeout(Duration::from_secs(10)).unwrap()
    }

    fn send(&mut self, command: &str) {
        writeln!(self.child.stdin.as_mut().unwrap(), "{command}").unwrap();
    }
}

impl Drop for PlayerProcess {
    fn drop(&mut self) {
        match self.child.try_wait().expect("check player subprocess") {
            Some(_) => {}
            None => {
                self.child.kill().expect("stop player subprocess");
                self.child.wait().expect("reap player subprocess");
            }
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "the isolated process scope is outside the library")]
fn temporary_home() -> tempfile::TempDir {
    let mut builder = tempfile::Builder::new();
    builder.prefix("bae-instance-");
    #[cfg(unix)]
    let home = builder.tempdir_in("/tmp");
    #[cfg(windows)]
    let home = builder.tempdir();
    home.unwrap()
}

fn request(directory: &Path, first: &str) -> OpenRequest {
    OpenRequest {
        directory: directory.to_owned(),
        arguments: vec![first.into(), "".into(), native_relative_path()],
    }
}

#[cfg(unix)]
fn native_relative_path() -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(b"relative/\xff\nfile".to_vec())
}

#[cfg(windows)]
fn native_relative_path() -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(&[b'r' as u16, b'\\' as u16, 0xd800, b'\n' as u16])
}

fn start(home: &Path, edition: Edition, request: OpenRequest) -> Result<Launch, LaunchError> {
    launch_in(home, edition, request, Instant::now() + Duration::from_secs(10))
}

#[test]
fn player_process() {
    let Some(home) = std::env::var_os("BAE_TEST_INSTANCE_HOME").map(PathBuf::from) else {
        return;
    };
    let name = std::env::var("BAE_TEST_INSTANCE_ARGUMENT").unwrap();
    let mut commands = io::stdin().lock().lines();
    println!("\ninstance:ready");
    assert_eq!(commands.next().unwrap().unwrap(), "start");
    match start(&home, Edition::Bae, request(&home, &name)).unwrap() {
        Launch::Forwarded => println!("instance:forwarded"),
        Launch::Primary(primary) => {
            println!("instance:primary");
            assert_eq!(commands.next().unwrap().unwrap(), "drain");
            while let Ok(queued) = primary.requests.try_recv() {
                let first = queued.arguments[0].to_str().unwrap();
                assert_eq!(queued, request(&home, first));
                println!("instance:open {first}");
            }
            println!("instance:drained");
        }
    }
}

#[test]
fn second_launch_waits_for_the_window() {
    let home = temporary_home();
    let scope = Scope::open(home.path()).unwrap();
    let election = scope.election_lock(Instant::now() + EXCHANGE_LIMIT).unwrap();

    let mut first = PlayerProcess::spawn(home.path(), "first");
    let mut second = PlayerProcess::spawn(home.path(), "second");
    assert_eq!(first.event(), "ready");
    assert_eq!(second.event(), "ready");
    first.send("start");
    second.send("start");
    drop(election);

    let (winner, winner_name, follower, follower_name) = match first.event().as_str() {
        "primary" => (&mut first, "first", &mut second, "second"),
        "forwarded" => (&mut second, "second", &mut first, "first"),
        event => panic!("unexpected player event {event}"),
    };
    if winner_name == "first" {
        assert_eq!(follower.event(), "forwarded");
    } else {
        assert_eq!(winner.event(), "primary");
    }

    winner.send("drain");
    assert_eq!(winner.event(), format!("open {winner_name}"));
    assert_eq!(winner.event(), format!("open {follower_name}"));
    assert_eq!(winner.event(), "drained");
    assert!(winner.child.wait().unwrap().success());
    assert!(follower.child.wait().unwrap().success());

    let Launch::Primary(next) =
        start(home.path(), Edition::Bae, request(home.path(), "next")).unwrap()
    else {
        panic!("a launch after exit starts the player");
    };
    assert_eq!(next.requests.try_recv().unwrap(), request(home.path(), "next"));
}

#[test]
fn handoff_failure_respects_the_lifetime_lock() {
    let home = temporary_home();
    let path = home.path();
    let Launch::Primary(primary) = start(path, Edition::Bae, request(path, "first")).unwrap()
    else {
        panic!("the first launch starts the player");
    };
    assert!(matches!(
        start(path, Edition::Baeium, request(path, "edition")),
        Err(LaunchError::OtherEdition(Edition::Bae))
    ));
    let mut malformed =
        Scope::open(path).unwrap().connect(Instant::now() + EXCHANGE_LIMIT).unwrap();
    assert_eq!(read_greeting(&mut malformed).unwrap(), Edition::Bae);
    malformed.write_all(&9_u32.to_le_bytes()).unwrap();
    malformed.write_all(&[1, 255, 255, 255, 255, 0, 0, 0, 0]).unwrap();
    assert!(matches!(Reply::read(&mut malformed).unwrap(), Reply::Invalid));
    drop(malformed);
    assert!(matches!(start(path, Edition::Bae, request(path, "forwarded")), Ok(Launch::Forwarded)));
    primary.set_accepting(false);
    assert!(matches!(
        start(path, Edition::Bae, request(path, "closing")),
        Err(LaunchError::Rejected("the player is closing"))
    ));
    primary.set_accepting(true);
    assert!(matches!(start(path, Edition::Bae, request(path, "cancelled")), Ok(Launch::Forwarded)));
    assert_eq!(primary.requests.try_recv().unwrap(), request(path, "first"));
    assert_eq!(primary.requests.try_recv().unwrap(), request(path, "forwarded"));
    assert_eq!(primary.requests.try_recv().unwrap(), request(path, "cancelled"));
    assert!(primary.requests.is_empty());
    drop(primary);

    let scope = Scope::open(path).unwrap();
    let lifetime = scope.lifetime_lock().unwrap().unwrap();
    let (listener, stop) = scope.listen().unwrap();
    thread::scope(|threads| {
        threads.spawn(move || {
            let mut stream = listener.accept().unwrap().unwrap();
            protocol::greet(&mut stream, Edition::Bae).unwrap();
            let frame = Frame::read(&mut stream).unwrap();
            assert_eq!(frame.decode().unwrap(), request(path, "no acknowledgement"));
            // Closing after the complete frame makes delivery uncertain.
        });
        assert!(matches!(
            start(path, Edition::Bae, request(path, "no acknowledgement")),
            Err(LaunchError::Uncertain(_))
        ));
    });
    drop(stop);
    drop(lifetime);
}

#[test]
#[cfg(unix)]
fn a_closed_peer_leaves_its_acknowledgement_readable() {
    let home = temporary_home();
    let scope = Scope::open(home.path()).unwrap();
    let (listener, _stop) = scope.listen().unwrap();
    let mut client = scope.connect(Instant::now() + EXCHANGE_LIMIT).unwrap();
    let mut server = listener.accept().unwrap().unwrap();
    Reply::Accepted.write(&mut server).unwrap();
    drop(server);

    assert!(matches!(Reply::read(&mut client).unwrap(), Reply::Accepted));
}

#[test]
fn an_unresponsive_player_keeps_the_right_to_open_its_library() {
    let home = temporary_home();
    let scope = Scope::open(home.path()).unwrap();
    let lifetime = scope.lifetime_lock().unwrap().unwrap();
    let (_listener, _stop) = scope.listen().unwrap();
    assert!(matches!(
        launch_in(
            home.path(),
            Edition::Bae,
            request(home.path(), "waiting"),
            Instant::now() + Duration::from_millis(100),
        ),
        Err(LaunchError::Handoff(error)) if error.kind() == io::ErrorKind::TimedOut
    ));
    assert!(scope.lifetime_lock().unwrap().is_none());
    drop(lifetime);
}

#[test]
fn launch_takes_over_after_the_listener_dies_before_delivery() {
    let home = temporary_home();
    let path = home.path();
    let scope = Scope::open(path).unwrap();
    let lifetime = scope.lifetime_lock().unwrap().unwrap();
    let (listener, _stop) = scope.listen().unwrap();
    thread::scope(|threads| {
        threads.spawn(move || {
            let stream = listener.accept().unwrap().unwrap();
            // Let the next election observe the completed shutdown. On
            // Windows the stream disconnects the client before it closes
            // the server handle, which still reserves the pipe name.
            let _election = scope.election_lock(Instant::now() + EXCHANGE_LIMIT).unwrap();
            drop(stream);
            drop(listener);
            drop(lifetime);
        });
        let Launch::Primary(primary) =
            start(path, Edition::Bae, request(path, "take over")).unwrap()
        else {
            panic!("the second launch takes over before it sends the request");
        };
        assert_eq!(primary.requests.try_recv().unwrap(), request(path, "take over"));
    });
}

#[test]
fn a_full_launch_queue_rejects_requests_without_changing_order() {
    let home = temporary_home();
    let path = home.path();
    let Launch::Primary(primary) = start(path, Edition::Bae, request(path, "first")).unwrap()
    else {
        panic!("the first launch starts the player");
    };
    for index in 1..QUEUE_CAPACITY {
        let name = index.to_string();
        assert!(matches!(start(path, Edition::Bae, request(path, &name)), Ok(Launch::Forwarded)));
    }
    assert!(matches!(
        start(path, Edition::Bae, request(path, "overflow")),
        Err(LaunchError::Rejected("the open request queue is full"))
    ));
    assert_eq!(primary.requests.try_recv().unwrap(), request(path, "first"));
    for index in 1..QUEUE_CAPACITY {
        assert_eq!(primary.requests.try_recv().unwrap(), request(path, &index.to_string()));
    }
    assert!(primary.requests.is_empty());
}

#[test]
#[cfg(unix)]
#[expect(clippy::disallowed_methods, reason = "the test changes its private process directory")]
fn launch_rejects_a_directory_other_users_can_enter() {
    use std::os::unix::fs::PermissionsExt;

    let home = temporary_home();
    let path = home.path();
    let directory = path.join(".bae-instance");
    std::fs::create_dir(&directory).unwrap();
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(
        start(path, Edition::Bae, request(path, "shared")),
        Err(LaunchError::Setup(error)) if error.kind() == io::ErrorKind::PermissionDenied
    ));
}

#[test]
#[cfg(windows)]
fn windows_pipe_names_separate_homes_and_refuse_a_second_server() {
    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_PIPE_BUSY};

    let first_home = temporary_home();
    let second_home = temporary_home();
    let first = Scope::open(first_home.path()).unwrap();
    let second = Scope::open(second_home.path()).unwrap();
    let (_first_listener, _first_stop) = first.listen().unwrap();
    let (_second_listener, _second_stop) = second.listen().unwrap();
    let Err(error) = first.listen() else {
        panic!("a second server opened the first home's pipe");
    };
    // Both FILE_FLAG_FIRST_PIPE_INSTANCE and the one-instance limit
    // prevent another listener from opening this pipe.
    assert!(
        matches!(
            error.raw_os_error().map(|code| code as u32),
            Some(ERROR_ACCESS_DENIED | ERROR_PIPE_BUSY)
        ),
        "unexpected error opening the same pipe twice: {error}"
    );
}

#[cfg(all(feature = "dev-reset", unix))]
#[test]
fn a_dev_reset_launch_names_its_profile_and_opens_nothing() {
    let arguments: [OsString; 2] = ["--dev-reset".into(), "/profiles/dev.toml".into()];
    assert_eq!(dev_reset_profile(&arguments).unwrap().as_deref(), Some("/profiles/dev.toml"));
    assert!(OpenRequest::from_launch("/".into(), arguments).arguments.is_empty());
    assert_eq!(dev_reset_profile(&["--".into(), "--dev-reset".into()]).unwrap(), None);
    assert!(dev_reset_profile(&["--dev-reset".into()]).is_err());
}
