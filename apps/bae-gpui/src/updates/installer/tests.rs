use std::{
    collections::HashMap,
    env,
    process::{Child, Command, Stdio},
    time::Duration,
};

use ed25519_dalek::SigningKey;
use semver::Version;
use velopack::{
    locator::VelopackLocatorConfig,
    process::{wait_for_process_to_exit, WaitResult},
};

use super::*;
use crate::{
    instance::Edition,
    updates::{
        release::{Distribution, Target},
        stage::clean_obsolete,
    },
};

/// The variable that makes [`waiting_child`] wait, and says for what.
const WAIT: &str = "BAE_TEST_WAITING_CHILD";
const CHILD: [&str; 2] = ["--exact", "updates::installer::tests::waiting_child"];

#[test]
fn waiting_child() {
    match env::var(WAIT).as_deref() {
        Ok("input") => {
            io::copy(&mut io::stdin().lock(), &mut io::sink()).unwrap();
        }
        Ok("kill") => loop {
            std::thread::park();
        },
        _ => {}
    }
}

/// The test program at `program`, which waits for its standard input to close. It runs beside the
/// test program, whose folder has the libraries that a copy of it loads.
fn child_of(program: &Path) -> Child {
    Command::new(program)
        .args(CHILD)
        .current_dir(env::current_exe().unwrap().parent().unwrap())
        .env(WAIT, "input")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}

fn end(child: &mut Child) {
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
}

fn installation(root: &Path) -> Installation {
    Installation {
        distribution: Distribution { edition: Edition::Bae, target: Target::WindowsX64 },
        version: Version::new(0, 2, 0),
        key: SigningKey::from_bytes(&[1; 32]).verifying_key(),
        locator: VelopackLocatorConfig {
            RootAppDir: root.join("app"),
            UpdateExePath: root.join("app").join(UPDATER),
            PackagesDir: root.to_owned(),
            ManifestPath: Default::default(),
            CurrentBinaryDir: Default::default(),
            IsPortable: false,
        },
        storage: root.to_owned(),
        application_id: String::new(),
    }
}

#[test]
fn an_installer_runs_until_its_process_ends() {
    let mut child = child_of(&env::current_exe().unwrap());
    let installer = Installer::of(child.id(), child.as_handle(), PathBuf::new()).unwrap();
    assert!(installer.runs().unwrap());
    let other = Installer { started: installer.started + 1, ..installer.clone() };
    assert!(!other.runs().unwrap());
    end(&mut child);
    assert!(!installer.runs().unwrap());
}

#[test]
fn a_launch_during_an_install_hands_over() {
    let storage = tempfile::tempdir().unwrap();
    let installation = installation(storage.path());
    let packages = storage.path().join("package-0.3.0-test");
    let mut child = child_of(&env::current_exe().unwrap());
    let installer = Installer::of(child.id(), child.as_handle(), packages.clone()).unwrap();
    let attempt = Attempt {
        tag: "windows-v0.3".into(),
        feed: String::new(),
        signature: String::new(),
        tried_before: false,
        dismissed: false,
        installer: Some(installer),
    };
    replace_json_file(&storage.path().join(ATTEMPT), &attempt).unwrap();
    let request =
        OpenRequest { directory: storage.path().to_owned(), arguments: vec!["folder".into()] };
    let started = |restarted: bool| {
        let mut started = Vec::new();
        let handed_over = hand_over(&installation, restarted, &request, |updater, arguments| {
            started.push((updater.to_owned(), arguments));
            Ok(())
        });
        assert_eq!(handed_over, !started.is_empty());
        started
    };

    let arguments: Vec<OsString> = vec![
        "start".into(),
        "--waitPid".into(),
        child.id().to_string().into(),
        "--silent".into(),
        "--root".into(),
        installation.locator.RootAppDir.clone().into(),
        "--packageDir".into(),
        packages.clone().into(),
        "--".into(),
        storage.path().join("folder").into(),
    ];
    assert_eq!(started(false), [(packages.join(UPDATER), arguments)]);
    assert!(started(true).is_empty());
    end(&mut child);
    assert!(started(false).is_empty());
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn a_package_whose_updater_runs_stays() {
    let storage = tempfile::tempdir().unwrap();
    let installation = installation(storage.path());
    let packages = storage.path().join("package-0.2.0-test");
    fs::create_dir(&packages).unwrap();
    let updater = packages.join(UPDATER);
    fs::copy(env::current_exe().unwrap(), &updater).unwrap();
    let package = packages.join("package.nupkg");
    fs::write(&package, b"fixture").unwrap();
    let mut child = child_of(&updater);

    clean_obsolete(&installation).unwrap();
    assert!(updater.is_file() && package.is_file());
    end(&mut child);
    clean_obsolete(&installation).unwrap();
    assert!(!packages.exists());
}

#[test]
fn an_installer_that_bae_cannot_record_is_ended() {
    let storage = tempfile::tempdir().unwrap();
    let program = env::current_exe().unwrap();
    let process = run_process(
        &program,
        CHILD.iter().map(Into::into).collect(),
        program.parent(),
        false,
        Some(HashMap::from([(WAIT.to_owned(), "kill".to_owned())])),
    )
    .unwrap();

    let missing = storage.path().join("missing").join(ATTEMPT);
    assert!(record_installer(&missing, &process, storage.path().join("package")).is_err());
    let ended = wait_for_process_to_exit(&process, Some(Duration::from_secs(10)));
    if matches!(ended, Ok(WaitResult::WaitTimeout)) {
        kill_process(&process).unwrap();
    }
    assert!(matches!(ended, Ok(WaitResult::ExitCode(1))), "{ended:?}");
}
