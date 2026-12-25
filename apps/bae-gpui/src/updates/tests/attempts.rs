//! What the next launch and quit do about an install that bae started.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use gpui::TestAppContext;
use semver::Version;
use velopack::lockfile::LockFile;

use super::{
    asking, distribution, fixture, heard, installed, installed_copy, manifest, no_reports,
    package_source, package_source_of, update_service, FixtureSource, PACKAGE, UPDATE,
};
use crate::{
    diagnostics::{BugEvent, CrashCapture, Reporter},
    updates::{
        app_updates::{AppUpdates, RunningCopy, UpdateStatus},
        installation::Installation,
        stage::{self, Check, PreviousAttempt},
        UpdateError,
    },
};

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn update_helper_starts_after_successful_close() {
    let (_root, mut installation, source) = fixture();
    let cancelled = AtomicBool::new(false);
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &cancelled, &no_reports(), |_| {}).unwrap()
    else {
        panic!("expected a staged package");
    };
    let service = update_service(installation.clone(), Some(update));
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
    let refuse_spawn = |_, _: &Installation, _| panic!("quit has not completed");
    service.begin_quit();
    service.apply_pending(refuse_spawn).unwrap();
    service.cancel_quit();
    service.apply_pending(refuse_spawn).unwrap();
    assert_eq!(service.staged_version(), Some(Version::parse(UPDATE).unwrap()));
    service.begin_quit();
    service.finish_quit();
    let mut spawns = 0;
    service
        .apply_pending(|update, installation, restart| {
            assert!(!restart, "a plain quit installs with no restart");
            update.apply_with(installation, |asset| {
                spawns += 1;
                assert_eq!(asset.FileName, PACKAGE);
                assert_eq!(retried(installation), Version::new(0, 10, 0));
                Ok(())
            })
        })
        .unwrap();
    service.apply_pending(refuse_spawn).unwrap();
    assert_eq!(spawns, 1);
    blocked_install(&installation, &source);
    let mut failure = failed(&installation);
    assert!(failure.visible());
    failure.dismiss().unwrap();
    assert!(!failed(&installation).visible());
    assert!(matches!(
        stage::stage(
            &installation,
            &source,
            Some(failure.version()),
            &cancelled,
            &no_reports(),
            |_| {}
        )
        .unwrap(),
        Check::Suppressed(_)
    ));
    installation.version = Version::new(0, 10, 0);
    assert!(stage::previous_attempt(&installation, &no_reports()).unwrap().is_none());
    stage::clean_obsolete(&installation).unwrap();
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
}

#[test]
fn update_spawn_failure_is_available_at_the_next_launch() {
    let (_root, installation, source) = fixture();
    let Check::Ready(update) =
        stage::stage(&installation, &source, None, &AtomicBool::new(false), &no_reports(), |_| {})
            .unwrap()
    else {
        panic!("expected a staged package");
    };
    let error = update
        .apply_with(&installation, |_| Err(std::io::Error::other("fixture spawn failed").into()))
        .unwrap_err();
    assert!(
        matches!(error, UpdateError::Files(ref error) if error.to_string() == "fixture spawn failed")
    );
    assert_eq!(retried(&installation), Version::new(0, 10, 0));
}

/// The version that the launch finds it is to try again.
fn retried(installation: &Installation) -> Version {
    match stage::previous_attempt(installation, &no_reports()).unwrap() {
        Some(PreviousAttempt::Retry(version)) => version,
        _ => panic!("expected an install to try again"),
    }
}

/// The install that the launch finds it is to tell the person of.
fn failed(installation: &Installation) -> stage::FailedAttempt {
    match stage::previous_attempt(installation, &no_reports()).unwrap() {
        Some(PreviousAttempt::Failed(failure)) => failure,
        _ => panic!("expected a failed install"),
    }
}

/// Stage the update of `source` and start its install, which installs nothing.
fn blocked_install(installation: &Installation, source: &FixtureSource) {
    let Check::Ready(update) =
        stage::stage(installation, source, None, &AtomicBool::new(false), &no_reports(), |_| {})
            .unwrap()
    else {
        panic!("expected a staged package");
    };
    update.apply_with(installation, |_| Ok(())).unwrap();
}

/// The folder of the one staged package.
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn package_folder(installation: &Installation) -> PathBuf {
    fs::read_dir(&installation.storage)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.is_dir())
        .expect("a package is staged")
}

/// The lock of `package`, taken as Velopack's installer takes it.
fn installer_lock(package: &Path) -> LockFile {
    LockFile::try_acquire_lock(package.join(".velopack_lock")).unwrap()
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn a_launch_leaves_a_running_install_alone(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    blocked_install(&installation, &source);
    let package = package_folder(&installation);
    let installer = installer_lock(&package);
    let (service, _) = installed(installation.clone(), source);
    let app = asking(installed_copy(service.clone()), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    cx.run_until_parked();
    assert!(app.notices(cx).is_empty());
    assert!(app.status(cx).is_none());
    assert_eq!(service.staged_version(), None);
    assert!(package.is_dir());
    assert!(installation.storage.join("attempt.json").is_file());
    drop(installer);
    assert_eq!(retried(&installation), Version::new(0, 10, 0));
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn a_launch_from_the_replaced_appimage_counts_no_failure(cx: &mut TestAppContext) {
    let (root, installation, source) = fixture();
    blocked_install(&installation, &source);
    let updated = root.path().join("updated.AppImage");
    fs::write(&updated, b"the updated AppImage").unwrap();
    fs::rename(updated, &installation.locator.RootAppDir).unwrap();
    let (service, _) = installed(installation.clone(), source);
    let app = asking(installed_copy(service.clone()), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    cx.run_until_parked();
    assert!(app.notices(cx).is_empty());
    assert!(app.status(cx).is_none());
    assert_eq!(service.staged_version(), None);
    assert_eq!(fs::read_dir(&installation.storage).unwrap().count(), 0);
}

#[test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn cleaning_leaves_a_package_the_installer_uses() {
    let (_root, mut installation, source) = fixture();
    blocked_install(&installation, &source);
    let package = package_folder(&installation);
    let installer = installer_lock(&package);
    installation.version = Version::new(0, 10, 0);
    stage::clean_obsolete(&installation).unwrap();
    assert!(package.is_dir());
    drop(installer);
    stage::clean_obsolete(&installation).unwrap();
    assert!(!package.exists());
}

#[gpui::test]
fn a_blocked_install_is_staged_again_at_the_next_launch(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    blocked_install(&installation, &source);
    let (service, _) = installed(installation, source);
    let app = asking(installed_copy(service.clone()), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    cx.run_until_parked();
    assert!(app.notices(cx).is_empty(), "one blocked install shows no notice");
    assert!(matches!(app.status(cx), Some(UpdateStatus::Ready(_))));
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
}

#[gpui::test]
fn a_second_blocked_install_tells_the_person_and_skips_the_version(
    first_launch: &mut TestAppContext,
    second_launch: &mut TestAppContext,
) {
    let (_root, installation, source) = fixture();
    blocked_install(&installation, &source);
    let (service, _) = installed(installation.clone(), source);
    let app = asking(installed_copy(service.clone()), first_launch);
    app.updates.update(first_launch, AppUpdates::check_at_launch);
    first_launch.run_until_parked();
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
    service.begin_quit();
    service.finish_quit();
    service
        .apply_pending(|update, installation, _| update.apply_with(installation, |_| Ok(())))
        .unwrap();

    let source = package_source(distribution(), &manifest(distribution(), UPDATE));
    let (service, _) = installed(installation, source);
    let app = asking(installed_copy(service.clone()), second_launch);
    app.updates.update(second_launch, AppUpdates::check_at_launch);
    second_launch.run_until_parked();
    assert_eq!(heard(&mut app.notice(second_launch)).0, "bae could not install the update");
    assert_eq!(service.staged_version(), None);
    assert!(app.status(second_launch).is_none());
}

#[test]
fn a_newer_release_is_tried_again_after_a_blocked_one() {
    let (_root, installation, source) = fixture();
    blocked_install(&installation, &source);
    blocked_install(&installation, &source);
    let newer = package_source_of(distribution(), 11, &manifest(distribution(), "0.11.0"));
    blocked_install(&installation, &newer);
    assert_eq!(retried(&installation), Version::new(0, 11, 0));
}

#[gpui::test]
fn a_request_retries_the_version_the_launch_check_skips(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    blocked_install(&installation, &source);
    blocked_install(&installation, &source);
    source.checks.store(0, Ordering::SeqCst);
    let (service, checks) = installed(installation, source);
    let app = asking(installed_copy(service.clone()), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    app.request(cx);
    cx.run_until_parked();
    assert_eq!(checks.load(Ordering::SeqCst), 2);
    assert_eq!(service.staged_version(), Some(Version::new(0, 10, 0)));
}

/// Sends the operation of each bug reported to it.
struct Reports(mpsc::Sender<String>);

impl CrashCapture for Reports {
    fn capture(&mut self, event: BugEvent<'_>) {
        self.0.send(event.operation.to_owned()).unwrap();
    }

    fn close(self: Box<Self>) -> io::Result<()> {
        Ok(())
    }
}

/// Leave an attempt record cut short, and return its path.
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn cut_short_record(installation: &Installation) -> PathBuf {
    let path = installation.storage.join("attempt.json");
    fs::write(&path, br#"{"tag":"#).unwrap();
    path
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn an_unreadable_attempt_record_is_reported_and_removed_at_launch(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    let record = cut_short_record(&installation);
    let (service, _) = installed(installation, source);
    let (sender, reported) = mpsc::channel();
    let reporter = Reporter::new(Some(Box::new(Reports(sender))));
    let app = asking(|_| RunningCopy::installed(service, reporter), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    cx.run_until_parked();
    assert!(matches!(app.status(cx), Some(UpdateStatus::Ready(_))));
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Read the attempted update"]);
    assert!(!record.exists());
}

#[gpui::test]
fn an_unreadable_attempt_record_is_reported_and_replaced_at_quit(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    cut_short_record(&installation);
    let (service, _) = installed(installation.clone(), source);
    let (sender, reported) = mpsc::channel();
    let reporter = Reporter::new(Some(Box::new(Reports(sender))));
    let app = asking(
        {
            let service = service.clone();
            |_| RunningCopy::installed(service, reporter)
        },
        cx,
    );
    app.request(cx);
    cx.run_until_parked();
    service.begin_quit();
    service.finish_quit();
    service
        .apply_pending(|update, installation, _| update.apply_with(installation, |_| Ok(())))
        .unwrap();
    assert_eq!(retried(&installation), Version::new(0, 10, 0));
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Read the attempted update"]);
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the fixtures contain no music library files")]
fn a_retry_leaves_one_package_folder(cx: &mut TestAppContext) {
    let (_root, installation, source) = fixture();
    blocked_install(&installation, &source);
    let storage = installation.storage.clone();
    let (service, _) = installed(installation, source);
    let app = asking(installed_copy(service), cx);
    app.updates.update(cx, AppUpdates::check_at_launch);
    cx.run_until_parked();
    let packages = fs::read_dir(storage)
        .unwrap()
        .filter(|entry| {
            entry.as_ref().unwrap().file_name().to_string_lossy().starts_with("package-")
        })
        .count();
    assert_eq!(packages, 1);
}
