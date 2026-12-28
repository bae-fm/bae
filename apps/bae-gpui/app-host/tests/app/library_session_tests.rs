use std::{
    cell::{Cell, RefCell},
    future::Future,
    rc::Rc,
    sync::Arc,
};

use bae_gpui::{
    instance::{Edition, OpenRequest},
    updates::{installed_check_for_test, UpdateService},
    QuitChange, RootView,
};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeErrorCategory, BridgeMemberRef, BridgeMembersView,
    BridgeOpenError, BridgeReplacedBy, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    BootstrapOutcome, CreateLibraryForm, HostWiring, LibraryHost, LibrarySessionOpener, Outcome,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{
    fake_alone, FakeAppHandle, FakeBridgeHost, FakeLibrary, FakePreparedLibrary, OwedAnswers,
    RecordedCall,
};
use bae_gpui_services::file_panels::FilePanel;
use bae_gpui_work_budgets::{
    check_for_updates, failed_switch_from_main_window, open_activity_from_title_bar,
    restart_for_update, switch_from_main_window, WorkBudget,
};
use gpui::{AppContext, TestAppContext};

use crate::FakeApp;

#[gpui::test]
async fn library_session_shows_a_failed_close_after_a_cancelled_seed(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("failed-seed");
    library.seed = Err(BridgeError::Cancelled);
    library.close =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture could not close"));
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert_eq!(app.shown_error_detail().as_deref(), Some("The fixture could not close"));
    assert!(app.window.visual.debug_bounds("open-library-failed-seed").is_some());
    app.finish();
}

async fn discovery_failure_window() -> FakeApp {
    let mut host = FakeBridgeHost::empty_device();
    host.discovery = Err(BridgeError::diagnostic(
        BridgeErrorCategory::Network,
        "The fixture refused the request",
    ));
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

#[gpui::test]
async fn library_session_opens_discovery_details(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    let details =
        app.window.visual.debug_bounds("library-details").expect("the notice offers Details");
    let retry = app.window.visual.debug_bounds("retry-library").expect("the notice offers Retry");
    assert!(app.window.visual.debug_bounds("alert-causes").is_none());
    app.interaction(
        WorkBudget::discrete("Show library error details")
            .allow_draws(3, "The alert draws its bundled icon when the image decoder delivers it"),
        |window| window.click("library-details"),
    );
    assert!(app.window.visual.debug_bounds("alert-causes").is_some());
    assert_eq!(app.window.visual.debug_bounds("library-details"), Some(details));
    assert_eq!(app.window.visual.debug_bounds("retry-library"), Some(retry));
    app.finish();
}

#[gpui::test]
async fn library_session_copies_discovery_details(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    app.window.click("library-details");
    app.interaction(WorkBudget::discrete("Copy library error details"), |window| {
        window.click("alert-copy");
    });
    assert!(app.window.visual.debug_bounds("alert-causes").is_some());
    assert_eq!(
        app.window.visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("The fixture refused the request")
    );
    app.finish();
}

#[gpui::test]
async fn library_session_dismisses_discovery_details(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    app.window.click("library-details");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("alert-causes").is_some());
    app.interaction(WorkBudget::discrete("Dismiss library error details"), |window| {
        window.click("alert-answer-0");
    });
    assert!(app.window.visual.debug_bounds("alert-causes").is_none());
    assert!(app.window.visual.debug_bounds("library-details").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    app.finish();
}

#[gpui::test]
async fn library_session_retries_discovery(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    app.interaction(
        WorkBudget::discrete("Retry finding libraries").allow_draws(
            5,
            "The finding indicator and the welcome's own read appear before the result",
        ),
        |window| window.click("retry-library"),
    );
    assert!(app.window.visual.debug_bounds("library-details").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    let calls = app.host.line.calls();
    let names: Vec<_> = calls.iter().map(|call| call.name.as_str()).collect();
    // The menu bar reads the libraries as bae starts, and each time the welcome screen appears,
    // it reads them and what is under way.
    assert_eq!(
        names,
        [
            "unfinished_removal",
            "list_libraries",
            "list_libraries",
            "list_libraries",
            "unfinished_setup",
            "unfinished_removal",
            "list_libraries",
            "list_libraries",
            "unfinished_setup"
        ]
    );
    app.finish();
}

/// An open library whose close fails, with what its window says about each quit.
async fn unclosable_library() -> (FakeApp, Rc<RefCell<Vec<QuitChange>>>) {
    let mut library = FakeLibrary::new("unclosable");
    library.close =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture could not close"));
    let app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let heard = changes.clone();
    let root = app.root.entity(&app.cx).expect("the test window is open");
    app.cx.update(|cx| {
        cx.subscribe(&root, move |_, change: &QuitChange, _| heard.borrow_mut().push(*change))
            .detach();
    });
    (app, changes)
}

#[gpui::test]
async fn library_session_quits_at_the_second_close_after_a_failed_one(_cx: &mut TestAppContext) {
    let (mut app, changes) = unclosable_library().await;

    let budget = WorkBudget::discrete("Close the window over a library").allow_draws(
        5,
        "The closing screen, its step, the welcome with its alert and the welcome's two reads",
    );
    app.interaction(budget, |window| {
        assert!(!window.visual.simulate_close(), "the library closes before the window");
    });
    assert_eq!(app.shown_error_detail().as_deref(), Some("The fixture could not close"));
    assert!(app.window.visual.debug_bounds("open-library-unclosable").is_some());
    assert_eq!(*changes.borrow(), [QuitChange::Started, QuitChange::Cancelled]);

    assert!(app.window.visual.simulate_close(), "no library is left to close");
    assert_eq!(app.host.line.call_count("close_library"), 1);
    app.finish();
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "a launch names a folder of the computer")]
async fn library_session_opens_a_launchs_folder_after_a_cancelled_quit(_cx: &mut TestAppContext) {
    // No work budget: the launch arrives from another process, and no input draws.
    let (mut app, _changes) = unclosable_library().await;
    assert!(!app.window.visual.simulate_close(), "the library closes before the window");
    app.settle().unwrap();
    app.window.click("alert-answer-0");
    app.settle().unwrap();
    app.window.click("open-library-unclosable");
    app.settle().unwrap();

    let folder = tempfile::tempdir().expect("create a folder to import");
    app.root
        .update(&mut app.cx, |root, _, cx| {
            let request = OpenRequest::from_launch(folder.path().into(), [".".into()]);
            root.receive_open(request, Edition::Bae, cx);
        })
        .expect("the test window is open");
    app.settle().unwrap();

    assert_eq!(app.host.line.call_count("add_watched_folder"), 1);
    // This close fails as the first did, and leaves no library for the last one.
    assert!(!app.window.visual.simulate_close(), "the library closes before the window");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn library_session_closes_the_window_after_a_switch_replaces_its_close(
    _cx: &mut TestAppContext,
) {
    // No work budget: the switch arrives before the close draws its answer.
    let host = FakeBridgeHost::with_library(FakeLibrary::new("kept"));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();

    assert!(!app.window.visual.simulate_close(), "the library closes before the window");
    app.root
        .update(&mut app.cx, |root, _, cx| root.switch_library("kept".into(), cx))
        .expect("the test window is open")
        .expect("the host has started");
    app.settle().unwrap();

    assert!(!app.window.visual.simulate_close(), "the library closes before the window");
    app.settle().unwrap();
    assert!(app.cx.windows().is_empty());
    app.finish();
}

/// The app over `host` as an installed release, which quits as Windows and Linux do.
async fn installed_app(host: FakeBridgeHost) -> FakeApp {
    let service = UpdateService::unchecked_for_test();
    let app = FakeApp::open_updating(host, |cx| installed_check_for_test(service, cx)).await;
    app.settle().unwrap();
    app
}

#[gpui::test]
async fn library_session_stays_open_when_a_switch_replaces_a_saving_quit(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("kept"));
    let mut app = installed_app(host).await;

    app.counted(WorkBudget::discrete("Switch libraries while the window closes"), |app| {
        app.host.line.hold("save_playback");
        assert!(!app.window.visual.simulate_close(), "playback saves before the window closes");
        app.switch_library("kept");
        app.host.line.release("save_playback");
    });

    assert_eq!(app.cx.windows().len(), 1, "the switch cancelled the quit");
    app.assert_library_shows();
    assert_eq!(app.host.line.call_count("close_library"), 0);
    app.finish();
}

/// A running app with `second` beside the library it opened, which quits as Windows and Linux do.
async fn quitting_app(second: FakeLibrary) -> FakeApp {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(second));
    installed_app(host).await
}

/// Asks for library-2, closes the window while its open runs and playback has yet to save, and
/// hands on each answer but the save's. `answered` checks the app then. The window closes once
/// the save ends.
fn quit_during_a_switch(app: &mut FakeApp, draws: usize, answered: impl FnOnce(&mut FakeApp)) {
    close_during_a_switch(app, draws, answered);
    assert!(app.cx.windows().is_empty(), "no newer request replaced the quit");
}

/// [`quit_during_a_switch`], without saying whether the window closed.
fn close_during_a_switch(app: &mut FakeApp, draws: usize, answered: impl FnOnce(&mut FakeApp)) {
    let budget = WorkBudget::discrete("Close the window while a switch runs")
        .allow_draws(draws, "The switch shows its opening and each answer before the quit");
    app.counted(budget, |app| {
        app.host.line.hold("save_playback");
        app.host.line.hold("open_library");
        app.switch_library("library-2");
        app.cx.run_until_parked();
        assert!(!app.window.visual.simulate_close(), "playback saves before the window closes");
        app.host.line.release("open_library");
        while app.host.line.hand_on_next() {
            app.cx.run_until_parked();
        }
        answered(app);
        app.host.line.release("save_playback");
    });
}

fn assert_shows(app: &mut FakeApp, id: &'static str) {
    assert!(app.window.visual.debug_bounds(id).is_some(), "{id} shows");
}

fn stopped_replacement(by: BridgeReplacedBy) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-2");
    library.open = Err(BridgeOpenError::ReplacementUnfinished {
        by,
        error: BridgeError::diagnostic(
            BridgeErrorCategory::ReplacementUnfinished { by },
            "The fixture stopped partway",
        ),
    });
    library
}

#[gpui::test]
async fn library_session_quits_after_a_switch_ends_on_a_locked_keychain(_cx: &mut TestAppContext) {
    let mut locked = FakeLibrary::new("library-2");
    locked.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let mut app = quitting_app(locked).await;
    quit_during_a_switch(&mut app, 4, |app| assert_shows(app, "library-locked-title"));
    app.finish();
}

#[gpui::test]
async fn library_session_quits_after_a_switch_finds_an_unfinished_restore(
    _cx: &mut TestAppContext,
) {
    let mut app = quitting_app(stopped_replacement(BridgeReplacedBy::Restore)).await;
    app.host
        .bootstrap
        .answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    quit_during_a_switch(&mut app, 7, |app| assert_shows(app, "welcome-code-scan"));
    app.finish();
}

#[gpui::test]
async fn library_session_stays_open_when_an_unfinished_restore_is_cancelled_during_a_quit(
    _cx: &mut TestAppContext,
) {
    let mut app = quitting_app(stopped_replacement(BridgeReplacedBy::Restore)).await;
    app.host
        .bootstrap
        .answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    close_during_a_switch(&mut app, 9, |app| {
        app.window.click("welcome-code-cancel");
        app.cx.run_until_parked();
    });

    assert_eq!(app.cx.windows().len(), 1, "cancelling the restore cancelled the quit");
    app.assert_library_shows();
    app.finish();
}

#[gpui::test]
async fn library_session_stays_open_when_the_save_fails_after_a_switch(_cx: &mut TestAppContext) {
    let mut kept = FakeLibrary::new("kept");
    kept.save_playback =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Config, "The fixture could not save"));
    let mut host = FakeBridgeHost::with_library(kept);
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    let mut app = installed_app(host).await;

    close_during_a_switch(&mut app, 11, |_| {});

    assert_eq!(app.cx.windows().len(), 1, "the failed save cancelled the quit");
    assert_eq!(app.shown_error_detail().as_deref(), Some("The fixture could not save"));
    app.finish();
}

#[gpui::test]
async fn library_session_quits_after_a_switch_finds_a_reset_that_fails(_cx: &mut TestAppContext) {
    let mut app = quitting_app(stopped_replacement(BridgeReplacedBy::Reset)).await;
    app.host
        .bootstrap
        .answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    quit_during_a_switch(&mut app, 6, |app| assert_shows(app, "reset-close"));
    app.finish();
}

#[gpui::test]
async fn library_session_quits_after_a_switch_finds_a_reset_that_succeeds(
    _cx: &mut TestAppContext,
) {
    let mut app = quitting_app(stopped_replacement(BridgeReplacedBy::Reset)).await;
    let library = Arc::new(app.host.prepared(Arc::new(FakeLibrary::new("library-2"))));
    app.host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    quit_during_a_switch(&mut app, 15, |app| {
        // Opening the reset's library closes the one whose save is pending, which ends the save.
        assert!(app.cx.windows().is_empty(), "the quit went on");
    });
    app.finish();
}

/// How many times the app has asked core to open a library by its id.
fn opens_by_id(app: &FakeApp) -> usize {
    app.host.line.call_count("open_library")
}

#[gpui::test]
async fn unlock_retries_pending_library_once(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("locked-library");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    app.window.visual.deactivate_window();
    app.settle().unwrap();
    assert_eq!(opens_by_id(&app), 1);

    let root = app.root;
    let budget = || {
        WorkBudget::discrete("Retry opening a locked library")
            .allow_draws(4, "The app shows finding and opening before the retry result")
    };
    // The window is activated as the computer wakes and its session unlocks.
    app.counted(budget(), |app| {
        app.window.visual.update(|window, _| window.activate_window());
        root.update(&mut app.cx, |root, _, cx| {
            root.retry_locked_open(cx);
            root.retry_locked_open(cx);
        })
        .expect("the test window is open");
    });
    assert_eq!(opens_by_id(&app), 2);

    app.interaction(budget(), |window| window.click("retry-library"));
    assert_eq!(opens_by_id(&app), 3);

    let other = Arc::new(app.host.prepared(Arc::new(FakeLibrary::new("other"))));
    root.update(&mut app.cx, |root, _, cx| root.open_prepared_library(other, None, cx))
        .expect("the test window is open")
        .expect("the host has started");
    app.settle().unwrap();
    let unlocked = WorkBudget::discrete("Unlock with another library open")
        .allow_draws(0, "An unlock that opens no library changes nothing on screen");
    app.counted(unlocked, |app| {
        root.update(&mut app.cx, |root, _, cx| root.retry_locked_open(cx))
            .expect("the test window is open");
    });
    assert_eq!(opens_by_id(&app), 3);
    app.finish();
}

#[gpui::test]
async fn library_session_retries_a_locked_open_by_id(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("locked-library");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("library-locked-title").is_some());
    app.interaction(
        WorkBudget::discrete("Retry opening a locked library")
            .allow_draws(4, "The app shows finding and opening before the retry result"),
        |window| window.click("retry-library"),
    );
    assert!(app.window.visual.debug_bounds("library-locked-title").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    assert!(app.window.visual.debug_bounds("library-details").is_none());
    let opens = app.host.line.calls_of("open_library");
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[0], opens[1]);
    app.finish();
}

#[gpui::test]
async fn library_session_cancels_a_picker_request_when_switching(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let answers = Rc::new(RefCell::new(Vec::new()));
    let answered = answers.clone();
    app.cx.update(|cx| {
        app.root
            .update(cx, |root, _, cx| {
                root.open_library_file_panel(
                    FilePanel::directory(None),
                    move |result, _, _| answered.borrow_mut().push(result),
                    cx,
                )
                .expect("the first library has a picker session")
                .unwrap();
                root.switch_library("library-2".into(), cx).unwrap();
            })
            .unwrap();
    });
    app.settle().unwrap();
    assert_eq!(*answers.borrow(), [Ok(None)]);
    app.window.shortcut("ctrl-w");
    app.settle().unwrap();
    assert!(app.cx.windows().is_empty());
    app.finish();
}

/// The calls that open and close library sessions.
fn session_calls(app: &FakeApp) -> Vec<RecordedCall> {
    app.host
        .line
        .calls()
        .into_iter()
        .filter(|call| matches!(call.name.as_str(), "open_library" | "open" | "close_library"))
        .collect()
}

/// Whether the window shows that a library's keychain is locked, with its *Try again*.
fn shows_the_locked_screen(app: &mut FakeApp) -> bool {
    app.window.visual.debug_bounds("retry-library").is_some()
}

/// Whether the window says that a library could not be opened, as the Activity panel does.
fn says_it_could_not_open(app: &mut FakeApp) -> bool {
    app.window.painted_words().join(" ").contains("Could not open")
}

fn switch(app: &mut FakeApp, id: &str) {
    app.cx.update(|cx| {
        app.root.update(cx, |root, _, cx| root.switch_library(id.into(), cx)).unwrap().unwrap();
    });
    app.settle().unwrap();
}

/// The members of a library whose person is `name`, with the `initials` that the title bar's
/// person button draws.
fn person_named(name: &str, initials: &str) -> BridgeMembersView {
    fake_alone(BridgeMemberRef {
        member: "member-1".into(),
        name: name.into(),
        initials: initials.into(),
        avatar_version: None,
    })
}

/// Whether the title bar's person button draws the initials `tile`.
fn draws_initials(app: &mut FakeApp, tile: &'static str) -> bool {
    app.window.visual.debug_bounds(tile).is_some()
}

/// Spec, §5.6: another library opens in place of the open one.
#[gpui::test]
async fn library_session_follows_a_profile_and_switches_in_the_same_window(
    _cx: &mut TestAppContext,
) {
    let first = FakeLibrary::new("library-1");
    first.set_members(Ok(person_named("Rowan", "R")));
    let second = FakeLibrary::new("library-2");
    second.set_members(Ok(person_named("Sage", "S")));
    let mut host = FakeBridgeHost::with_library(first);
    host.libraries.push(Arc::new(second));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    assert!(draws_initials(&mut app, "avatar-initials-R"));

    let library = app.host.libraries[0].clone();
    let renamed = WorkBudget::discrete("The person's name changes")
        .allow_draws(1, "The person button draws the new initial");
    app.counted(renamed, |_| library.set_members(Ok(person_named("Tamsin", "T"))));
    assert!(draws_initials(&mut app, "avatar-initials-T"));

    let main_window = app.root.update(&mut app.cx, |root, _, _| root.main_window_view());
    let first_window = main_window.unwrap().expect("the library's main window shows");
    app.counted(switch_from_main_window(), |app| app.switch_library("library-2"));
    assert!(draws_initials(&mut app, "avatar-initials-S"));
    assert!(first_window.upgrade().is_none(), "the first library's window is released");
    assert_eq!(app.cx.windows().len(), 1);
    assert_eq!(
        session_calls(&app),
        [
            RecordedCall::new("open_library", "library-1, false"),
            RecordedCall::new("open_library", "library-2, false"),
            RecordedCall::new("close_library", "false"),
        ]
    );
    app.finish();
}

#[gpui::test]
async fn library_session_rechecks_the_discogs_key_of_each_library_it_opens(
    _cx: &mut TestAppContext,
) {
    let mut refused = FakeLibrary::new("library-2");
    refused.config_edit =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"));
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(refused));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let checks = |app: &FakeApp| app.host.line.call_count("revalidate_discogs_token");
    assert_eq!(checks(&app), 1);

    // The second library's check fails, and no alert shows the failure.
    switch(&mut app, "library-2");
    assert_eq!(checks(&app), 2);
    assert!(app.window.visual.debug_bounds("alert").is_none());
    app.finish();
}

#[gpui::test]
async fn library_session_keeps_the_open_library_through_a_failed_switch(_cx: &mut TestAppContext) {
    let mut broken = FakeLibrary::new("library-2");
    broken.open = Err(BridgeOpenError::Failed {
        error: BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"),
    });
    let mut locked = FakeLibrary::new("library-3");
    locked.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::Config, "Fixture failure"),
    });
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(broken));
    host.libraries.push(Arc::new(locked));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();

    app.counted(failed_switch_from_main_window(), |app| app.switch_library("library-2"));
    app.assert_library_shows();
    assert!(!shows_the_locked_screen(&mut app));
    app.interaction(open_activity_from_title_bar(), |window| window.click("activity-button"));
    assert!(says_it_could_not_open(&mut app));
    let locked = WorkBudget::discrete("Switch to a library whose keychain is locked")
        .allow_draws(3, "The app draws the opening, its refusal and the locked screen");
    app.counted(locked, |app| app.switch_library("library-3"));
    assert!(shows_the_locked_screen(&mut app));
    // Asking for the library that is still open shows it again, opening nothing.
    let back = WorkBudget::discrete("Ask for the open library from the locked screen").allow_draws(
        1,
        "The app draws the open library's main window in place of the locked screen",
    );
    app.counted(back, |app| app.switch_library("library-1"));
    assert!(!shows_the_locked_screen(&mut app));
    app.assert_library_shows();
    // A later request drops why the switch failed, so Activity has nothing to show.
    assert!(app.window.visual.debug_bounds("activity-button").is_none());
    assert_eq!(
        session_calls(&app),
        [
            RecordedCall::new("open_library", "library-1, false"),
            RecordedCall::new("open_library", "library-2, false"),
            RecordedCall::new("open_library", "library-3, false"),
        ]
    );
    app.finish();
}

#[gpui::test]
async fn library_session_gives_up_an_open_for_the_open_library(_cx: &mut TestAppContext) {
    let mut broken = FakeLibrary::new("library-2");
    broken.open = Err(BridgeOpenError::Failed {
        error: BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"),
    });
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(broken));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();

    let budget = WorkBudget::discrete("Pick the open library while another one opens")
        .allow_draws(3, "GPUI draws as each library is asked for, and once as the app settles");
    app.counted(budget, |app| {
        app.host.line.hold("open_library");
        app.switch_library("library-2");
        app.cx.run_until_parked();
        app.switch_library("library-1");
        app.host.line.release("open_library");
        while app.host.line.hand_on_next() {
            app.cx.run_until_parked();
        }
    });

    app.assert_library_shows();
    app.cx.update(|cx| {
        app.root.update(cx, |root, _, cx| assert!(root.load_error(cx).is_none())).unwrap();
    });
    assert_eq!(
        session_calls(&app),
        [
            RecordedCall::new("open_library", "library-1, false"),
            RecordedCall::new("open_library", "library-2, false"),
        ]
    );
    app.finish();
}

#[gpui::test]
async fn library_session_opens_a_created_library_before_closing_the_open_one(
    _cx: &mut TestAppContext,
) {
    let host = FakeBridgeHost::device_with_a_library();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("created"))));
    let app = FakeApp::open(host).await;
    app.settle().unwrap();

    let unanswered = UnansweredCount::default();
    let form = app.cx.update(|cx| cx.new(|_| CreateLibraryForm::default()));
    let created = Rc::new(RefCell::new(Vec::new()));
    app.cx.update(|cx| {
        let created = created.clone();
        cx.subscribe(&form, move |_, library: &Arc<FakePreparedLibrary>, _| {
            created.borrow_mut().push(library.clone());
        })
        .detach();
        form.update(cx, |form, cx| {
            form.set_name("Robin".into(), cx);
            form.create(
                app.host.clone(),
                "Test computer".into(),
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                &unanswered,
                |error| panic!("{error}"),
                cx,
            );
        });
    });
    app.settle().unwrap();
    app.cx.update(|cx| {
        assert_eq!(created.borrow().len(), 1, "the form emits the library once");
        let prepared = created.borrow_mut().remove(0);
        app.root
            .update(cx, |root, _, cx| root.open_prepared_library(prepared, None, cx))
            .unwrap()
            .unwrap();
    });
    app.settle().unwrap();
    assert_eq!(
        session_calls(&app),
        [
            RecordedCall::new("open_library", "library-1, false"),
            RecordedCall::new("open", "false"),
            RecordedCall::new("close_library", "false"),
        ]
    );
    app.finish();
}

/// The result of `future` once the fake has answered each call it makes.
async fn answered<T: 'static>(
    line: &OwedAnswers,
    future: impl Future<Output = T> + 'static,
    cx: &mut TestAppContext,
) -> T {
    let task = cx.foreground_executor().spawn(future);
    cx.run_until_parked();
    while line.hand_on_next() {
        cx.run_until_parked();
    }
    task.await
}

type Opener = LibrarySessionOpener<FakeAppHandle, &'static str>;

fn opener(cx: &TestAppContext) -> Rc<Opener> {
    Rc::new(LibrarySessionOpener::new(cx.executor(), "en".into(), |_, _| "the service"))
}

/// A host of `library`, and `opener`'s open of it by its id, which the opener finds superseded
/// once `current` says no.
fn open_by_id(
    opener: Rc<Opener>,
    library: FakeLibrary,
    current: impl Fn() -> bool + 'static,
    cx: &mut TestAppContext,
) -> (Arc<FakeBridgeHost>, impl Future<Output = Outcome<&'static str>> + 'static) {
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let id = host.libraries[0].library.id.clone();
    let wiring = HostWiring::new(
        host.clone(),
        BugReports::new(Arc::new(RecordingBugReporter::default())),
        UnansweredCount::default(),
    );
    let (opening, _progress) =
        cx.update(|cx| wiring.open_progress(|error, _| panic!("{error}"), cx));
    let mut app = cx.to_async();
    let outcome =
        async move { opener.open_by_id(&wiring, id, false, opening, current, &mut app).await };
    (host, outcome)
}

/// The calls of `host` that opened and closed a library.
fn opens_and_closes(host: &FakeBridgeHost) -> Vec<String> {
    let calls = host.line.calls().into_iter().map(|call| call.name);
    calls.filter(|name| matches!(name.as_str(), "open_library" | "close_library")).collect()
}

/// How the opener ends an open of `library` by its id, asked for while `current`, and the calls
/// that opened and closed it.
async fn open_outcome(
    library: FakeLibrary,
    current: bool,
    cx: &mut TestAppContext,
) -> (Outcome<&'static str>, Vec<String>) {
    let (host, outcome) = open_by_id(opener(cx), library, move || current, cx);
    let outcome = answered(&host.line, outcome, cx).await;
    (outcome, opens_and_closes(&host))
}

#[gpui::test]
async fn library_session_opens_with_the_service_it_makes(cx: &mut TestAppContext) {
    let (outcome, calls) = open_outcome(FakeLibrary::new("opened"), true, cx).await;
    assert!(matches!(outcome, Outcome::Opened("the service")), "{outcome:?}");
    assert_eq!(calls, ["open_library"]);
}

#[gpui::test]
async fn refused_keychain_is_its_own_outcome(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("locked");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let (outcome, calls) = open_outcome(library, true, cx).await;
    assert!(matches!(outcome, Outcome::KeychainLocked), "{outcome:?}");
    assert_eq!(calls, ["open_library"]);
}

#[gpui::test]
async fn library_session_supersedes_an_open_and_closes_its_handle(cx: &mut TestAppContext) {
    let (outcome, calls) = open_outcome(FakeLibrary::new("superseded"), false, cx).await;
    assert!(matches!(outcome, Outcome::Superseded), "{outcome:?}");
    assert_eq!(calls, ["open_library", "close_library"]);
}

#[gpui::test]
async fn other_open_failures_still_fail(cx: &mut TestAppContext) {
    let broken =
        BridgeError::diagnostic(BridgeErrorCategory::Keyring, "The fixture's keyring is broken");
    let mut library = FakeLibrary::new("broken-keyring");
    library.open = Err(BridgeOpenError::Failed { error: broken });
    let (outcome, calls) = open_outcome(library, true, cx).await;
    assert!(matches!(outcome, Outcome::Failed { .. }), "{outcome:?}");
    assert_eq!(calls, ["open_library"]);
}

#[gpui::test]
async fn a_replaced_open_that_fails_is_superseded(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("replaced");
    library.open =
        Err(BridgeOpenError::Failed { error: BridgeError::internal("The fixture does not open") });
    let (outcome, calls) = open_outcome(library, false, cx).await;
    assert!(matches!(outcome, Outcome::Superseded), "{outcome:?}");
    assert_eq!(calls, ["open_library"]);
}

#[gpui::test]
async fn a_replaced_open_that_meets_a_locked_keychain_is_superseded(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("replaced-locked");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let (outcome, calls) = open_outcome(library, false, cx).await;
    assert!(matches!(outcome, Outcome::Superseded), "{outcome:?}");
    assert_eq!(calls, ["open_library"]);
}

#[gpui::test]
async fn superseding_open_cancels_first(cx: &mut TestAppContext) {
    let opener = opener(cx);
    let current = Rc::new(Cell::new(true));
    let asked = current.clone();
    let (host, first) =
        open_by_id(opener.clone(), FakeLibrary::new("parked"), move || asked.get(), cx);
    host.line.hold("open_library");
    let first = cx.foreground_executor().spawn(first);
    cx.run_until_parked();

    // A second open of the same opener runs to its end while the first waits.
    let mut app = cx.to_async();
    let second = async move {
        let refused = BridgeError::internal("The fixture has no second library");
        opener
            .open_with(move || Err(BridgeOpenError::Failed { error: refused }), || true, &mut app)
            .await
    };
    let second = answered(&host.line, second, cx).await;
    assert!(matches!(second, Outcome::Failed { .. }), "{second:?}");
    assert_eq!(opens_and_closes(&host), ["open_library"]);

    current.set(false);
    host.line.release("open_library");
    let first = answered(&host.line, first, cx).await;
    assert!(matches!(first, Outcome::Superseded), "{first:?}");
    assert_eq!(opens_and_closes(&host), ["open_library", "close_library"]);
}

#[gpui::test]
async fn library_session_fails_with_the_settings_and_the_close_failures(cx: &mut TestAppContext) {
    let settings =
        BridgeError::diagnostic(BridgeErrorCategory::Config, "The fixture's settings are broken");
    let close = BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture stays open");
    let mut library = FakeLibrary::new("broken-settings");
    library.seed = Err(settings.clone());
    library.close = Err(close.clone());
    let (outcome, calls) = open_outcome(library, true, cx).await;
    let Outcome::Failed { error: BridgeOpenError::Failed { error }, cleanup } = outcome else {
        panic!("the open should fail");
    };
    assert_eq!((error, cleanup), (settings, Some(close)));
    assert_eq!(calls, ["open_library", "close_library"]);
}

#[gpui::test]
async fn restart_now_waits_for_playback_and_close(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("kept"));
    let service = UpdateService::staged_for_test();
    let installed = service.clone();
    let mut app = FakeApp::open_updating(host, |cx| installed_check_for_test(installed, cx)).await;
    app.settle().unwrap();
    let main = app.window.visual.update(|window, _| window.window_handle());
    let mut settings = app.open_companion(RootView::show_settings);
    settings.click("settings-pane-9");
    app.settle().unwrap();
    let before = app.cx.windows();
    app.counted(check_for_updates(), |_| settings.click("settings-check-for-updates"));
    let opened = app.cx.windows();
    let notice = opened.into_iter().find(|window| !before.contains(window));
    let mut notice = HarnessWindow::new(notice.expect("the notice opens"), &app.cx);

    app.counted(restart_for_update(), |app| {
        app.host.line.hold("save_playback");
        notice.click("update-restart");
        app.cx.run_until_parked();
        assert!(app.cx.windows().contains(&main), "playback saves before the window closes");
        app.host.line.release("save_playback");
    });

    assert!(!app.cx.windows().contains(&main));
    assert!(service.restarts_after_quit());
    let calls = app.host.line.calls();
    let names: Vec<_> = calls.iter().map(|call| call.name.as_str()).collect();
    let saved = names.iter().position(|name| *name == "save_playback").expect("playback saved");
    let closed =
        names.iter().position(|name| *name == "close_library").expect("the library closed");
    assert!(saved < closed, "{names:?}");
    // The test platform's quit leaves the notice and Settings open.
    app.close_windows_beside_the_main_one();
    app.finish();
}

/// A library that a create or a restore hands on open is read over that handle, and is not
/// opened again by its id.
#[gpui::test]
async fn retained_handle_skips_the_factory(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("retained");
    library.seed = Err(BridgeError::internal("The seed cannot be read"));
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let line = host.line.clone();
    let background = cx.executor();
    let executor = background.clone();
    let open = cx.foreground_executor().spawn(async move {
        let opening = host.clone().opening();
        host.open_library("retained".into(), false, opening, &executor).await
    });
    line.drawn_at_each_answer(|| cx.run_until_parked());
    let retained = open.await.expect("the fixture opens a handle");

    let opener = LibrarySessionOpener::new(background.clone(), "en".into(), |_, _| {
        panic!("a library whose seed fails makes no service")
    });
    let mut app_cx = cx.to_async();
    let outcome = cx.foreground_executor().spawn(async move {
        let handle = move || Ok(retained);
        opener.open_with(handle, || true, &mut app_cx).await
    });
    line.drawn_at_each_answer(|| cx.run_until_parked());

    let outcome: Outcome<()> = outcome.await;
    assert!(matches!(outcome, Outcome::Failed { cleanup: None, .. }));
    assert_eq!(line.call_count("open_library"), 1);
    assert_eq!(line.call_count("close_library"), 1);
}
