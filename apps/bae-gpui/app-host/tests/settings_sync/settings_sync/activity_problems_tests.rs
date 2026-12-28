use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeNotRunningTone, BridgeSubsonicNotRunning,
    BridgeSubsonicStatus, BridgeSyncIndicator,
};
use bae_gpui_bae_kit_services::{ActivityProblemId::*, ActivityProblems, AppProblem};
use bae_gpui_test_support::for_each_case;

fn indicator() -> BridgeSyncIndicator {
    BridgeSyncIndicator {
        spins: false,
        held: false,
        metadata_waiting: false,
        failure: Some(BridgeError::diagnostic(BridgeErrorCategory::Internal, "dns error")),
        full_disk: None,
    }
}

fn unread() -> BridgeError {
    BridgeError::internal("Couldn't read")
}

fn sign_in() -> AppProblem {
    AppProblem {
        id: SignInSettings,
        title: "Sign-in settings".into(),
        advice: None,
        error: unread(),
    }
}

fn four_problems() -> ActivityProblems {
    let mut problems = ActivityProblems::default();
    let library = AppProblem {
        id: LibraryLoad,
        title: "Could not open".into(),
        advice: None,
        error: unread(),
    };
    problems.update(
        &[sign_in(), library],
        Some(&indicator()),
        Some(&unread()),
        &BridgeSubsonicStatus::Off,
    );
    problems
}

#[test]
fn listed_order() {
    let problems = four_problems();
    assert_eq!(problems.listed(), [SignInSettings, LibraryLoad, SyncStatusUnread, SyncFailure]);
    assert!(problems.shown().eq(problems.listed().iter().copied()));
}

#[test]
fn dismissed_leaves_shown() {
    let mut problems = four_problems();
    problems.dismiss(LibraryLoad);
    assert_eq!(problems.listed().len(), 4);
    assert!(problems.shown().eq([SignInSettings, SyncStatusUnread, SyncFailure]));
}

#[test]
fn every_problem_dismissed() {
    let mut problems = ActivityProblems::default();
    problems.update(&[sign_in()], Some(&indicator()), None, &BridgeSubsonicStatus::Off);
    problems.dismiss(SignInSettings);
    problems.dismiss(SyncFailure);
    assert!(!problems.needs_attention());
}

#[test]
fn new_kind_needs_attention() {
    let mut problems = ActivityProblems::default();
    problems.update(&[sign_in()], None, None, &BridgeSubsonicStatus::Off);
    problems.dismiss(SignInSettings);
    assert!(!problems.needs_attention());
    problems.update(&[sign_in()], None, Some(&unread()), &BridgeSubsonicStatus::Off);
    assert!(problems.shown().eq([SyncStatusUnread]));
    assert!(problems.needs_attention());
}

#[test]
fn subsonic_not_running() {
    let status = BridgeSubsonicStatus::NotRunning {
        causes: vec![BridgeSubsonicNotRunning::PortTaken],
        tone: BridgeNotRunningTone::Warning,
    };
    let mut problems = ActivityProblems::default();
    problems.update(&[sign_in()], Some(&indicator()), None, &status);
    assert_eq!(problems.listed(), [SignInSettings, SyncFailure, SubsonicNotRunning]);
    problems.update(&[], None, None, &status);
    problems.dismiss(SubsonicNotRunning);
    assert!(!problems.needs_attention());
    problems.update(&[], None, None, &BridgeSubsonicStatus::Off);
    problems.update(&[], None, None, &status);
    assert!(problems.shown().eq([SubsonicNotRunning]));
}

#[test]
fn full_disk() {
    let status = BridgeSubsonicStatus::NotRunning {
        causes: vec![BridgeSubsonicNotRunning::PortTaken],
        tone: BridgeNotRunningTone::Warning,
    };
    let full = BridgeError::diagnostic(BridgeErrorCategory::DiskFull, "no space left");
    let indicator = BridgeSyncIndicator { full_disk: Some(full), ..indicator() };
    let mut problems = ActivityProblems::default();
    problems.update(&[sign_in()], Some(&indicator), None, &status);
    assert_eq!(problems.listed(), [SignInSettings, SyncFailure, FullDisk, SubsonicNotRunning]);
    problems.dismiss(FullDisk);
    assert!(problems.shown().eq([SignInSettings, SyncFailure, SubsonicNotRunning]));
    // Another read of the same full disk leaves it dismissed.
    problems.update(&[sign_in()], Some(&indicator), None, &status);
    assert!(problems.shown().eq([SignInSettings, SyncFailure, SubsonicNotRunning]));
}

fn subsonic_off_or_running(status: BridgeSubsonicStatus) {
    let mut problems = ActivityProblems::default();
    problems.update(&[], None, None, &status);
    assert!(!problems.needs_attention());
}

for_each_case!(subsonic_off_or_running:
    off => BridgeSubsonicStatus::Off,
    running => BridgeSubsonicStatus::Running { addresses: Vec::new() },
);
