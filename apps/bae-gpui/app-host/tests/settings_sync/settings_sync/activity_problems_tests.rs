use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeNotRunningTone, BridgeSubsonicNotRunning,
    BridgeSubsonicStatus, BridgeSyncIndicator,
};
use bae_gpui_bae_kit_services::{ActivityProblemId::*, ActivityProblems, AppProblem};

fn indicator() -> BridgeSyncIndicator {
    BridgeSyncIndicator {
        moving: false,
        held: false,
        failure: Some(BridgeError::diagnostic(BridgeErrorCategory::Internal, "dns error")),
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
        Some(&BridgeSubsonicStatus::Off),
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
    problems.update(&[sign_in()], Some(&indicator()), None, Some(&BridgeSubsonicStatus::Off));
    problems.dismiss(SignInSettings);
    problems.dismiss(SyncFailure);
    assert!(!problems.needs_attention());
}

#[test]
fn new_kind_needs_attention() {
    let mut problems = ActivityProblems::default();
    problems.update(&[sign_in()], None, None, Some(&BridgeSubsonicStatus::Off));
    problems.dismiss(SignInSettings);
    assert!(!problems.needs_attention());
    problems.update(&[sign_in()], None, Some(&unread()), Some(&BridgeSubsonicStatus::Off));
    assert!(problems.shown().eq([SyncStatusUnread]));
}

#[test]
fn subsonic_not_running() {
    let status = BridgeSubsonicStatus::NotRunning {
        causes: vec![BridgeSubsonicNotRunning::PortTaken],
        tone: BridgeNotRunningTone::Warning,
    };
    let mut problems = ActivityProblems::default();
    problems.update(&[sign_in()], Some(&indicator()), None, Some(&status));
    assert_eq!(problems.listed(), [SignInSettings, SyncFailure, SubsonicNotRunning]);
    problems.update(&[], None, None, Some(&status));
    problems.dismiss(SubsonicNotRunning);
    assert!(!problems.needs_attention());
    problems.update(&[], None, None, Some(&BridgeSubsonicStatus::Off));
    problems.update(&[], None, None, Some(&status));
    assert!(problems.shown().eq([SubsonicNotRunning]));
}

#[test]
fn subsonic_off_or_running() {
    let mut problems = ActivityProblems::default();
    for status in
        [BridgeSubsonicStatus::Off, BridgeSubsonicStatus::Running { addresses: Vec::new() }]
    {
        problems.update(&[], None, None, Some(&status));
        assert!(!problems.needs_attention());
    }
}
