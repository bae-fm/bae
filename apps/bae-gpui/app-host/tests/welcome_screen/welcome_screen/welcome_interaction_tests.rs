use std::{sync::Arc, time::Duration};

use bae_gpui::MainWindow;
use bae_gpui_bae_kit::{
    restore_preference::GpuiRestorePreference, BridgeClosingProgress, BridgeClosingStep,
    BridgeError, BridgeErrorCategory, BridgeLibraryStanding, BridgeLibraryState, BridgeOpenError,
    BridgeStandingState, BridgeStorageLocation, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{fake_now, FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::welcome_screen::invite;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, Modifiers, TestAppContext};

use bae_gpui_app_host::component_window::enabled;
use bae_gpui_app_test_support::HarnessWindow;

use crate::FakeApp;

fn diagnostic(category: BridgeErrorCategory, detail: &str) -> BridgeError {
    BridgeError::diagnostic(category, detail)
}

async fn welcome(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

/// [`welcome`] on a computer with Restore on launch on.
async fn restoring_welcome(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open_prepared(host, |folder| {
        GpuiRestorePreference::open(folder).set(true).expect("the choice saves");
    })
    .await;
    app.settle().unwrap();
    app
}

/// A device whose active library can't be read, so the launch shows the welcome with every
/// library listed.
fn unreadable_then(library: FakeLibrary) -> FakeBridgeHost {
    let mut broken = FakeLibrary::new("broken");
    broken.library.name = Some("Broken".into());
    broken.library.state = BridgeLibraryState::Unreadable {
        error: diagnostic(BridgeErrorCategory::Internal, "The fixture cannot read it"),
    };
    let mut host = FakeBridgeHost::empty_device();
    host.libraries = vec![Arc::new(broken), Arc::new(library)];
    host
}

/// What the open alert says.
fn alert_message(app: &mut FakeApp) -> Option<String> {
    app.window.activate_accessibility();
    app.settle().unwrap();
    app.window.alert_message()
}

fn texts(app: &mut FakeApp) -> Vec<String> {
    app.window.painted_texts().into_iter().map(|(text, _)| text).collect()
}

fn open_name_step(app: &mut FakeApp) {
    app.interaction(
        WorkBudget::discrete("Create a new library").allow_draws(3, "The field takes the focus"),
        |window| window.click("welcome-create"),
    );
}

mod create_new_library_asks_for_a_name {
    use super::*;

    #[gpui::test]
    async fn by_a_click(_cx: &mut TestAppContext) {
        let mut app = welcome(FakeBridgeHost::empty_device()).await;
        open_name_step(&mut app);
        assert!(app.window.visual.debug_bounds("welcome-create-title").is_some());
        for text in ["Start a new library", "Your name"] {
            assert!(shows(&mut app, text), "{text}: {:?}", texts(&mut app));
        }
        assert!(app.window.visual.debug_bounds("welcome-create").is_none());
        // Create stays off while the name is blank.
        app.window.click("welcome-create-confirm");
        app.settle().unwrap();
        assert!(app.host.line.arguments("create_library").is_empty());
        app.finish();
    }

    #[gpui::test]
    async fn by_return(_cx: &mut TestAppContext) {
        let mut app = welcome(FakeBridgeHost::empty_device()).await;
        app.interaction(
            WorkBudget::discrete("Press Return on the first screen")
                .allow_draws(3, "The field takes the focus"),
            |window| window.shortcut("enter"),
        );
        assert!(app.window.visual.debug_bounds("welcome-create-title").is_some());
        assert!(app.host.line.arguments("create_library").is_empty());
        app.finish();
    }
}

#[gpui::test]
async fn cancel_creation_returns_to_welcome(_cx: &mut TestAppContext) {
    let mut app = welcome(FakeBridgeHost::empty_device()).await;
    open_name_step(&mut app);
    app.interaction(
        WorkBudget::discrete("Cancel library creation")
            .allow_draws(3, "The home draws its logo again when it comes back"),
        |window| window.click("welcome-cancel"),
    );
    assert!(app.window.visual.debug_bounds("welcome-create").is_some());
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_none());
    app.finish();
}

/// Core runs a creation to its end, so the step offers no way out while it runs.
#[gpui::test]
async fn cancel_is_off_while_the_library_is_created(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = welcome(host).await;
    open_name_step(&mut app);
    app.window.type_text("Nora");
    app.host.line.hold("create_library");
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    assert!(!enabled(&mut app.window, "Cancel"));
    app.interaction(WorkBudget::discrete("Press Escape while the library is created"), |window| {
        window.shortcut("escape")
    });
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_some());
    app.host.line.release("create_library");
    app.settle().unwrap();
    assert_eq!(app.host.line.call_count("open"), 1);
    app.finish();
}

#[gpui::test]
async fn a_failed_creation_turns_cancel_on(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    let error = diagnostic(BridgeErrorCategory::Internal, "The fixture cannot create it");
    host.queue_creation(Err(error));
    let mut app = welcome(host).await;
    open_name_step(&mut app);
    app.window.type_text("Nora");
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    assert!(enabled(&mut app.window, "Cancel"));
    app.interaction(
        WorkBudget::discrete("Cancel a failed library creation")
            .allow_draws(3, "The home draws its logo again when it comes back"),
        |window| window.click("welcome-cancel"),
    );
    assert!(app.window.visual.debug_bounds("welcome-create").is_some());
    app.finish();
}

#[gpui::test]
async fn typing_a_name_turns_on_create(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = welcome(host).await;
    open_name_step(&mut app);
    app.interaction(
        WorkBudget::discrete("Type one character of the creator's name")
            .allow_draws(3, "The field draws the character and Create turns on"),
        |window| window.type_text("N"),
    );
    app.window.activate_accessibility();
    app.settle().unwrap();
    assert!(app.window.read_aria().iter().any(|aria| aria["value"] == "N"));
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    assert_eq!(app.host.line.call_count("create_library"), 1);
    app.finish();
}

#[gpui::test]
async fn create_opens_the_new_library(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = restoring_welcome(host).await;
    open_name_step(&mut app);
    app.interaction(
        WorkBudget::discrete("Type the creator's name")
            .allow_draws(10, "Each typed character draws the field"),
        |window| window.type_text("Nora"),
    );
    app.interaction(
        WorkBudget::discrete("Create the library").allow_draws(
            13,
            "The create and the open show their steps, then each of the library's first answers",
        ),
        |window| window.click("welcome-create-confirm"),
    );
    assert!(app.host.line.arguments("create_library")[0].contains("Nora, Test computer"));
    assert_eq!(app.host.line.arguments("open"), ["true"]);
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_none());
    assert!(app.window.visual.debug_bounds("welcome-create").is_none());
    assert!(shows(&mut app, "No albums"), "{:?}", texts(&mut app));
    app.finish();
}

#[gpui::test]
async fn clicking_a_library_opens_its_grid(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(FakeLibrary::new("library-2"))).await;
    app.interaction(
        WorkBudget::discrete("Open a listed library")
            .allow_draws(11, "The open shows its steps, then each of the library's first answers"),
        |window| window.click("open-library-library-2"),
    );
    let opened = app.host.line.arguments("open_library");
    assert_eq!(opened.len(), 1, "{opened:?}");
    assert!(opened[0].starts_with("library-2"), "{opened:?}");
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    assert!(shows(&mut app, "No albums"), "{:?}", texts(&mut app));
    let drawn = app.window.visual.update(|window, _| window.viewport_size());
    assert_eq!(drawn, MainWindow::DEFAULT_SIZE);
    app.finish();
}

#[gpui::test]
async fn the_keys_reach_the_window_after_the_welcome_opens_a_library(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(FakeLibrary::new("library-2"))).await;
    app.interaction(
        WorkBudget::discrete("Open a listed library")
            .allow_draws(11, "The open shows its steps, then each of the library's first answers"),
        |window| window.click("open-library-library-2"),
    );
    app.window.shortcut("ctrl-w");
    app.settle().unwrap();
    assert!(app.cx.windows().is_empty());
    app.finish();
}

#[gpui::test]
async fn trying_again_opens_the_locked_library(_cx: &mut TestAppContext) {
    let library = home_library();
    let error = diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked");
    *library.first_open.lock().unwrap() = Some(BridgeOpenError::KeychainLocked { error });
    let mut app = restoring_welcome(unreadable_then(library)).await;
    app.interaction(
        WorkBudget::discrete("Open a library while the keychain is locked")
            .allow_draws(8, "The open shows its steps before the locked screen"),
        |window| window.click("open-library-library-2"),
    );
    assert!(shows(&mut app, "Library locked"));
    app.interaction(
        WorkBudget::discrete("Try the locked library again")
            .allow_draws(11, "The open shows its steps, then each of the library's first answers"),
        |window| window.click("retry-library"),
    );
    assert_eq!(app.host.line.arguments("open_library"), ["library-2, true", "library-2, true"]);
    assert!(!shows(&mut app, "Library locked"));
    assert!(shows(&mut app, "No albums"), "{:?}", texts(&mut app));
    app.finish();
}

#[gpui::test]
async fn resize_builds_no_content(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(home_library())).await;
    let reads = app.host.line.calls().len();
    for (width, height) in [(660., 600.), (630., 600.), (630., 560.), (630., 520.)] {
        app.interaction(WorkBudget::resize("Resize the welcome window"), |window| {
            window.resize(size(px(width), px(height)))
        });
    }
    assert_eq!(app.host.line.calls().len(), reads);
    app.finish();
}

#[gpui::test]
async fn the_first_screen_names_its_actions_in_tab_order(_cx: &mut TestAppContext) {
    let mut app = welcome(FakeBridgeHost::empty_device()).await;
    app.window.activate_accessibility();
    app.settle().unwrap();
    for name in ["Create new library…", "Scan code", "Enter code"] {
        app.interaction(
            WorkBudget::discrete("Press Tab").allow_draws(2, "The focus ring moves"),
            |window| window.shortcut("tab"),
        );
        assert_eq!(app.window.focused_aria()["label"], name);
    }
    app.finish();
}

#[gpui::test]
async fn unreadable_name_and_state_show_under_the_name(_cx: &mut TestAppContext) {
    let mut unnamed = FakeLibrary::new("unnamed-library");
    unnamed.library.name = None;
    unnamed.library.state = BridgeLibraryState::NameUnreadable;
    let mut app = welcome(unreadable_then(unnamed)).await;
    let texts = texts(&mut app);
    assert!(texts.iter().any(|text| text == "unnamed-library"), "{texts:?}");
    assert!(texts.iter().any(|text| text.starts_with("Something went wrong")), "{texts:?}");
    assert!(app.window.visual.debug_bounds("open-library-unnamed-library").is_none());
    // The launch, the menu bar and the welcome each read the list.
    assert_eq!(app.host.line.call_count("list_libraries"), 3);
    assert!(app.host.line.arguments("library_standing").is_empty());
    app.finish();
}

#[gpui::test]
async fn failed_open_details_names_the_damaged_object(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("damaged-library");
    library.open = Err(BridgeOpenError::Failed {
        error: diagnostic(BridgeErrorCategory::Database, "object 12ab is damaged"),
    });
    let mut app = welcome(FakeBridgeHost::with_library(library)).await;
    assert!(shows(&mut app, "Could not open"), "{:?}", texts(&mut app));
    let opens = app.host.line.call_count("open_library");
    app.interaction(
        WorkBudget::discrete("Show why the library did not open")
            .allow_draws(3, "The alert draws its bundled icon when the image decoder delivers it"),
        |window| window.click("library-details"),
    );
    let texts = texts(&mut app);
    assert!(texts.iter().any(|text| text.contains("object 12ab is\u{a0}damaged")), "{texts:?}");
    app.window.activate_accessibility();
    app.settle().unwrap();
    app.window.accessible_node("DefaultButton", "OK");
    assert_eq!(app.host.line.call_count("open_library"), opens);
    app.window.click("alert-copy");
    let copied = app.window.visual.read_from_clipboard().and_then(|item| item.text());
    assert!(copied.is_some_and(|text| text.contains("object 12ab is damaged")));
    app.finish();
}

#[gpui::test]
async fn retrying_opens_the_busy_library(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("busy-library");
    let error = diagnostic(BridgeErrorCategory::Network, "The fixture is busy");
    *library.first_open.lock().unwrap() = Some(BridgeOpenError::Failed { error });
    let mut app = restoring_welcome(FakeBridgeHost::with_library(library)).await;
    assert!(shows(&mut app, "Could not open"), "{:?}", texts(&mut app));
    assert!(app.window.visual.debug_bounds("reset-library").is_none());
    app.interaction(
        WorkBudget::discrete("Retry opening a library")
            .allow_draws(11, "The open shows its steps, then each of the library's first answers"),
        |window| window.click("retry-library"),
    );
    assert_eq!(
        app.host.line.arguments("open_library"),
        ["busy-library, true", "busy-library, true"]
    );
    assert!(app.window.visual.debug_bounds("retry-library").is_none());
    assert!(shows(&mut app, "No albums"), "{:?}", texts(&mut app));
    app.finish();
}

/// The library of a computer whose listing has it second, after one that can't open.
fn home_library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-2");
    library.library.name = Some("Home library".into());
    library
}

fn synced_library() -> FakeLibrary {
    let mut library = home_library();
    let storage = BridgeStorageLocation::S3 {
        bucket: "household-music".into(),
        region: "us-west-2".into(),
        endpoint: None,
        profile: None,
    };
    library.library.state = BridgeLibraryState::Openable { storage: Some(storage) };
    library
}

fn shows(app: &mut FakeApp, text: &str) -> bool {
    texts(app).iter().any(|painted| painted == text)
}

/// Press the line of the open menu that says `title`.
pub(super) fn choose_line(window: &mut HarnessWindow, title: &str) {
    let painted = window.painted_texts();
    let line = painted.iter().find(|(text, _)| text == title);
    let (_, bounds) = line.unwrap_or_else(|| panic!("No line says {title}: {painted:?}"));
    window.visual.simulate_click(bounds.center(), Modifiers::none());
}

fn open_row_menu(app: &mut FakeApp) {
    app.interaction(
        WorkBudget::discrete("Open a library's menu").allow_draws(3, "The menu opens over it"),
        |window| window.click("library-more-library-2"),
    );
}

/// Ask to remove the home library from its menu's `title` line.
fn ask_to_remove(app: &mut FakeApp, title: &'static str) {
    open_row_menu(app);
    app.interaction(
        WorkBudget::discrete("Ask to remove a library")
            .allow_draws(8, "The count shows its steps before the question"),
        |window| choose_line(window, title),
    );
}

#[gpui::test]
async fn add_library_shows_three_actions(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(home_library())).await;
    app.window.activate_accessibility();
    app.interaction(
        WorkBudget::discrete("Open Add library").allow_draws(3, "The menu opens over it"),
        |window| window.click("welcome-add-library"),
    );
    let nodes = app.window.read_in_order();
    let menu = nodes.iter().find(|node| node["aria"]["role"] == "Menu").expect("the menu is open");
    let lines = app.window.menu_lines_below(menu);
    assert_eq!(lines, ["Create new library…", "Scan code…", "Enter code…"]);
    app.finish();
}

#[gpui::test]
async fn details_shows_standing_and_storage(_cx: &mut TestAppContext) {
    let mut library = synced_library();
    let last_synced = fake_now() - Duration::from_secs(7_200);
    library.standing = Ok(BridgeLibraryStanding {
        state: BridgeStandingState::UnsentChanges,
        last_synced: Some(last_synced),
    });
    let mut app = welcome(unreadable_then(library)).await;
    open_row_menu(&mut app);
    app.interaction(
        WorkBudget::discrete("Show a library's details")
            .allow_draws(4, "The details draw again with how the library stands"),
        |window| choose_line(window, "Details…"),
    );
    for text in ["Unsent changes", "2 hours ago", "household-music", "us-west-2"] {
        assert!(shows(&mut app, text), "{text}: {:?}", texts(&mut app));
    }
    assert_eq!(app.host.line.arguments("library_standing"), ["library-2"]);
    assert!(app.host.line.arguments("open_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn remove_asks_before_removing(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(synced_library())).await;
    ask_to_remove(&mut app, "Remove…");
    assert!(
        shows(&mut app, "Remove Home library from this\u{a0}computer?"),
        "{:?}",
        texts(&mut app)
    );
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_some());
    assert_eq!(
        alert_message(&mut app).as_deref(),
        Some("The library will remain in the cloud and on your other devices.")
    );
    assert_eq!(app.host.line.arguments("unsent_before_removal"), ["library-2"]);
    assert!(app.host.line.arguments("remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_join_that_resumes_closes_the_removals_question(_cx: &mut TestAppContext) {
    let host = unreadable_then(synced_library());
    host.bootstrap.unfinished_join(invite());
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    host.line.hold("unfinished_setup");
    let mut app = welcome(host).await;
    ask_to_remove(&mut app, "Remove…");
    app.host.line.release("unfinished_setup");
    app.settle().unwrap();
    assert_eq!(app.host.line.call_count("resume_join"), 1);
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    app.finish();
}

#[gpui::test]
async fn leaving_the_screen_stops_the_removal_read(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(synced_library())).await;
    app.host.line.hold("unsent_before_removal");
    open_row_menu(&mut app);
    choose_line(&mut app.window, "Remove…");
    app.cx.run_until_parked();
    app.window.click("welcome-add-library");
    app.cx.run_until_parked();

    app.interaction(
        WorkBudget::discrete("Leave the welcome while a removal is counted")
            .allow_draws(4, "The press, the release, the closed menu and the name step"),
        |window| choose_line(window, "Create new library…"),
    );

    app.host.line.release("unsent_before_removal");
    assert!(!app.host.line.hand_on_next(), "the count has nothing to answer");
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_some());
    app.finish();
}

/// Choose Remove… on the home library, whose count the test holds.
fn ask_and_hold_the_count(app: &mut FakeApp) {
    app.host.line.hold("unsent_before_removal");
    open_row_menu(app);
    choose_line(&mut app.window, "Remove…");
    app.cx.run_until_parked();
}

#[gpui::test]
async fn finishing_a_removal_drops_another_librarys_count(_cx: &mut TestAppContext) {
    let mut stopped = FakeLibrary::new("library-3");
    stopped.library.name = Some("Stopped library".into());
    stopped.library.state = BridgeLibraryState::DeletionUnfinished {
        line_key: "core.error.deletion_unfinished".into(),
    };
    let mut host = unreadable_then(synced_library());
    host.libraries.push(Arc::new(stopped));
    let mut app = welcome(host).await;
    ask_and_hold_the_count(&mut app);
    app.host.line.hold("finish_deletion");
    app.window.click("library-more-library-3");
    app.cx.run_until_parked();
    choose_line(&mut app.window, "Finish removing");
    app.cx.run_until_parked();

    app.host.line.release("unsent_before_removal");
    assert!(!app.host.line.hand_on_next(), "the count has nothing to answer");
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    app.host.line.release("finish_deletion");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    assert!(app.window.visual.debug_bounds("library-more-library-3").is_none());
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_some());
    assert!(app.host.line.arguments("remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn discarding_an_installation_drops_a_librarys_count(_cx: &mut TestAppContext) {
    let host = unreadable_then(synced_library());
    host.bootstrap.damaged_join("damaged-library".into());
    let mut app = welcome(host).await;
    ask_and_hold_the_count(&mut app);
    app.window.click("welcome-discard");
    app.cx.run_until_parked();

    app.host.line.release("unsent_before_removal");
    assert!(!app.host.line.hand_on_next(), "the count has nothing to answer");
    app.settle().unwrap();
    // The Discard question is the one alert: its Cancel leaves none.
    app.window.click("alert-answer-1");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    assert!(app.host.line.arguments("remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_failed_removal_is_said_before_the_lists_are_read_again(_cx: &mut TestAppContext) {
    let host = unreadable_then(synced_library());
    host.removals.answer_removal(Err(diagnostic(BridgeErrorCategory::Network, "offline")));
    let mut app = welcome(host).await;
    ask_to_remove(&mut app, "Remove…");
    app.host.line.hold("list_libraries");
    app.window.click("alert-answer-0");
    app.settle().unwrap();
    assert!(shows(&mut app, "Could not remove Home\u{a0}library"), "{:?}", texts(&mut app));
    app.host.line.release("list_libraries");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn cancel_removal_keeps_the_library(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(synced_library())).await;
    ask_to_remove(&mut app, "Remove…");
    app.interaction(
        WorkBudget::discrete("Cancel a removal").allow_draws(3, "The alert closes"),
        |window| window.click("alert-answer-1"),
    );
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_some());
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    assert!(app.host.line.arguments("remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn confirming_removal_shows_progress_and_removes_the_library(_cx: &mut TestAppContext) {
    let mut library = synced_library();
    library.closing_steps = vec![BridgeClosingProgress {
        step: BridgeClosingStep::DeletingFiles,
        key: "core.library.closing_step.deleting_files".into(),
        fraction: None,
    }];
    let mut other = FakeLibrary::new("library-3");
    other.library.name = Some("Other library".into());
    let mut host = unreadable_then(library);
    host.libraries.push(Arc::new(other));
    let mut app = restoring_welcome(host).await;
    ask_to_remove(&mut app, "Remove…");
    app.host.line.hold("remove_library");
    app.interaction(
        WorkBudget::discrete("Confirm the removal")
            .allow_draws(8, "The alert closes and the row shows the removal's steps"),
        |window| window.click("alert-answer-0"),
    );
    assert!(shows(&mut app, "Deleting this device’s files…"), "{:?}", texts(&mut app));
    // The other rows and Add library wait, and the row that runs stays and has no menu.
    assert!(shows(&mut app, "Home library"), "{:?}", texts(&mut app));
    assert!(!enabled(&mut app.window, "Other library"));
    assert!(app.window.visual.debug_bounds("library-more-library-2").is_none());
    app.window.click("welcome-add-library");
    app.cx.executor().run_until_parked();
    assert!(!shows(&mut app, "Scan code…"));
    app.host.line.release("remove_library");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    assert!(enabled(&mut app.window, "Other library"));
    assert_eq!(app.host.line.arguments("open_library"), ["library-2, false"]);
    assert_eq!(app.host.line.arguments("remove_library"), ["library-2"]);
    assert_eq!(app.host.line.call_count("list_libraries"), 4);
    app.finish();
}

#[gpui::test]
async fn delete_asks_before_deleting(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(home_library())).await;
    ask_to_remove(&mut app, "Delete…");
    assert!(shows(&mut app, "Delete Home\u{a0}library?"), "{:?}", texts(&mut app));
    assert_eq!(
        alert_message(&mut app).as_deref(),
        Some(
            "You have not synced this library. bae will delete it for good. Your audio files \
             stay in their folders."
        )
    );
    assert_eq!(app.host.line.arguments("unsent_before_removal"), ["library-2"]);
    assert!(app.host.line.arguments("remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn confirming_delete_takes_the_library_out_of_the_list(_cx: &mut TestAppContext) {
    let mut app = restoring_welcome(unreadable_then(home_library())).await;
    ask_to_remove(&mut app, "Delete…");
    app.interaction(
        WorkBudget::discrete("Delete a library")
            .allow_draws(8, "The removal shows its steps and the list is read again"),
        |window| window.click("alert-answer-0"),
    );
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    assert_eq!(app.host.line.arguments("open_library"), ["library-2, false"]);
    assert_eq!(app.host.line.arguments("remove_library"), ["library-2"]);
    app.finish();
}

/// [`home_library`] when it can't be opened.
fn unopenable_library() -> FakeLibrary {
    let mut library = home_library();
    library.library.state = BridgeLibraryState::Unreadable {
        error: diagnostic(BridgeErrorCategory::Database, "Unreadable settings"),
    };
    library
}

#[gpui::test]
async fn remove_unopenable_library_warns_of_uncounted_loss(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(unopenable_library())).await;
    ask_to_remove(&mut app, "Remove…");
    assert!(shows(&mut app, "Remove Home library from this\u{a0}computer?"));
    assert_eq!(
        alert_message(&mut app).as_deref(),
        Some(
            "bae cannot open this library, so you will lose any changes on this computer that \
             it has not sent. bae deletes the copy on this computer. A library kept in the \
             cloud stays there."
        )
    );
    assert!(app.host.line.arguments("unsent_before_removal").is_empty());
    assert!(app.host.line.arguments("remove_unopenable_library").is_empty());
    app.finish();
}

mod confirming_unopenable_removal_takes_the_library_out_of_the_list {
    use super::*;

    #[gpui::test]
    async fn one_of_two_libraries(_cx: &mut TestAppContext) {
        let mut library = unopenable_library();
        let steps = [
            (BridgeClosingStep::LeavingLibrary, "core.library.closing_step.leaving_library"),
            (BridgeClosingStep::DeletingFiles, "core.library.closing_step.deleting_files"),
        ];
        library.closing_steps = steps
            .map(|(step, key)| BridgeClosingProgress { step, key: key.into(), fraction: None })
            .into();
        let mut app = welcome(unreadable_then(library)).await;
        ask_to_remove(&mut app, "Remove…");
        app.host.line.hold("remove_unopenable_library");
        // What the window says, and whether the row has its menu, after each answer of the removal.
        let mut drawn = Vec::new();
        app.counted(
            WorkBudget::discrete("Remove a library that can't open")
                .allow_draws(8, "The alert closes and the row shows the removal's steps"),
            |app| {
                app.window.click("alert-answer-0");
                drawn = app.host.line.drawn_at_each_answer(|| {
                    app.cx.run_until_parked();
                    let menu = app.window.visual.debug_bounds("library-more-library-2");
                    (app.window.painted_words(), menu.is_some())
                });
            },
        );
        let first_saying = |words: &str| {
            let step = drawn.iter().position(|(texts, _)| texts.iter().any(|text| text == words));
            step.unwrap_or_else(|| panic!("The row never says {words}: {drawn:?}"))
        };
        let leaving = first_saying("Leaving the library…");
        assert!(leaving < first_saying("Deleting this device’s files…"), "{drawn:?}");
        assert!(drawn[leaving..].iter().all(|(_, menu)| !menu), "{drawn:?}");
        app.host.line.release("remove_unopenable_library");
        app.settle().unwrap();
        assert!(app.window.visual.debug_bounds("library-more-library-2").is_none());
        assert_eq!(app.host.line.arguments("remove_unopenable_library"), ["library-2"]);
        assert!(app.host.line.arguments("remove_library").is_empty());
        assert!(app.host.line.arguments("open_library").is_empty());
        app.finish();
    }

    #[gpui::test]
    async fn the_only_library(_cx: &mut TestAppContext) {
        let mut app = welcome(FakeBridgeHost::with_library(unopenable_library())).await;
        ask_to_remove(&mut app, "Remove…");
        app.interaction(
            WorkBudget::discrete("Remove the only library")
                .allow_draws(8, "The removal shows its steps and the list is read again"),
            |window| window.click("alert-answer-0"),
        );
        assert!(app.window.visual.debug_bounds("welcome-create").is_some());
        app.finish();
    }
}

#[gpui::test]
async fn an_interrupted_removal_offers_to_finish(_cx: &mut TestAppContext) {
    let mut library = home_library();
    library.library.state = BridgeLibraryState::DeletionUnfinished {
        line_key: "core.error.deletion_unfinished".into(),
    };
    let mut app = welcome(unreadable_then(library)).await;
    open_row_menu(&mut app);
    app.interaction(
        WorkBudget::discrete("Finish removing a library")
            .allow_draws(8, "The removal shows its steps and the list is read again"),
        |window| choose_line(window, "Finish removing"),
    );
    assert!(app.window.visual.debug_bounds("library-more-library-2").is_none());
    assert_eq!(app.host.line.call_count("finish_deletion"), 1);
    app.finish();
}

#[gpui::test]
async fn a_failed_removal_retries(_cx: &mut TestAppContext) {
    let host = unreadable_then(home_library());
    let error = diagnostic(BridgeErrorCategory::Network, "The storage did not answer");
    host.removals.answer_removal(Err(error));
    let mut app = welcome(host).await;
    ask_to_remove(&mut app, "Delete…");
    app.interaction(
        WorkBudget::discrete("Delete a library")
            .allow_draws(8, "The removal shows its steps before it says why it failed"),
        |window| window.click("alert-answer-0"),
    );
    assert!(shows(&mut app, "Could not remove Home\u{a0}library"), "{:?}", texts(&mut app));
    app.interaction(
        WorkBudget::discrete("Retry a removal")
            .allow_draws(8, "The removal shows its steps and the list is read again"),
        |window| window.click("alert-answer-0"),
    );
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    assert_eq!(app.host.line.call_count("remove_library"), 2);
    app.finish();
}

/// A device whose last removal left files on it, for a reason of `category`.
fn files_left(category: BridgeErrorCategory, can_retry: bool) -> FakeBridgeHost {
    with_files_left(FakeBridgeHost::empty_device(), category, can_retry)
}

/// `host`, whose last removal left files on it, for a reason of `category`.
fn with_files_left(
    mut host: FakeBridgeHost,
    category: BridgeErrorCategory,
    can_retry: bool,
) -> FakeBridgeHost {
    host.unfinished = Ok(Some(BridgeUnfinishedRemoval {
        error: diagnostic(category, "The files remain"),
        files_remain: true,
        can_retry,
    }));
    host
}

#[gpui::test]
async fn a_removal_that_left_files_offers_retry(_cx: &mut TestAppContext) {
    let mut app = welcome(files_left(BridgeErrorCategory::Network, true)).await;
    app.host.line.hold("finish_removals");
    app.counted(
        WorkBudget::discrete("Retry deleting a removed library's files").allow_draws(
            9,
            "Retry goes off and the finishing shows its step, then the notice leaves and the \
             list is read again",
        ),
        |app| {
            app.window.click("retry-removal");
            app.settle().unwrap();
            assert!(shows(app, "Could not remove the library"), "{:?}", texts(app));
            assert!(shows(app, "Finishing earlier removals…"), "{:?}", texts(app));
            // Retry is off, so a second press starts no second finishing.
            app.window.click("retry-removal");
            app.host.line.release("finish_removals");
        },
    );
    assert_eq!(app.host.line.call_count("finish_removals"), 1);
    assert!(app.window.visual.debug_bounds("retry-removal").is_none());
    assert!(!shows(&mut app, "Could not remove the library"), "{:?}", texts(&mut app));
    assert!(!shows(&mut app, "Finishing earlier removals…"), "{:?}", texts(&mut app));
    app.finish();
}

#[gpui::test]
async fn retry_is_off_while_a_library_is_removed(_cx: &mut TestAppContext) {
    let host =
        with_files_left(unreadable_then(unopenable_library()), BridgeErrorCategory::Network, true);
    let mut app = welcome(host).await;
    assert!(enabled(&mut app.window, "Retry"));
    ask_to_remove(&mut app, "Remove…");
    app.host.line.hold("remove_unopenable_library");
    app.counted(
        WorkBudget::discrete("Remove a library while files remain")
            .allow_draws(8, "The alert closes and the row shows the removal's steps"),
        |app| {
            app.window.click("alert-answer-0");
            app.settle().unwrap();
            assert!(!enabled(&mut app.window, "Retry"));
            app.host.line.release("remove_unopenable_library");
        },
    );
    assert!(app.window.visual.debug_bounds("library-more-library-2").is_none());
    app.finish();
}

#[gpui::test]
async fn a_removal_that_cannot_be_retried_offers_no_retry(_cx: &mut TestAppContext) {
    let mut app = welcome(files_left(BridgeErrorCategory::Database, false)).await;
    assert!(app.window.visual.debug_bounds("removal-details").is_some());
    assert!(app.window.visual.debug_bounds("retry-removal").is_none());
    app.finish();
}

/// The new library is not in the list read before it was made, so its failure waits for the next
/// read to say where it shows.
#[gpui::test]
async fn a_failed_open_shows_once_the_list_answers(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("new-library");
    library.open = Err(BridgeOpenError::Failed {
        error: diagnostic(BridgeErrorCategory::Network, "The fixture is busy"),
    });
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(library)));
    let mut app = welcome(host).await;
    open_name_step(&mut app);
    app.window.type_text("Nora");
    app.host.line.hold("list_libraries");
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("retry-library").is_none());
    app.host.line.release("list_libraries");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    app.finish();
}

#[gpui::test]
async fn the_floating_logo_draws_without_the_screen_around_it(_cx: &mut TestAppContext) {
    let mut app = welcome(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        ViewWorkCounter::install(cx)
    });
    app.window.visual.update(|window, _| window.refresh());
    app.cx.run_until_parked();
    counter.take();
    app.cx.executor().advance_clock(Duration::from_millis(16));
    app.window.visual.update(|window, cx| window.simulate_next_frame(cx));
    app.cx.run_until_parked();
    let drawn: Vec<_> =
        counter.take().into_values().flat_map(|work| work.renders.into_keys()).collect();
    assert!(drawn.iter().any(|view| view.ends_with("::FloatingLogo")), "{drawn:?}");
    assert!(!drawn.iter().any(|view| view.ends_with("::GpuiWelcome")), "{drawn:?}");
    app.cx.update(|cx| cx.set_reduce_motion(true));
    app.finish();
}
