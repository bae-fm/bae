use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    BridgeClosingProgress, BridgeClosingStep, BridgeError, BridgeErrorCategory,
    BridgeLibraryStanding, BridgeLibraryState, BridgeOpenError, BridgeStandingState,
    BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{fake_now, FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::welcome_screen::invite;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, Modifiers, TestAppContext};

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

fn calls(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls();
    calls.iter().filter(|call| call.name == name).map(|call| format!("{call:?}")).collect()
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

#[gpui::test]
async fn create_new_library_asks_for_a_name(_cx: &mut TestAppContext) {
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
    assert!(calls(&app, "create_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn return_on_the_first_screen_asks_for_a_name(_cx: &mut TestAppContext) {
    let mut app = welcome(FakeBridgeHost::empty_device()).await;
    app.interaction(
        WorkBudget::discrete("Press Return on the first screen")
            .allow_draws(3, "The field takes the focus"),
        |window| window.shortcut("enter"),
    );
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_some());
    assert!(calls(&app, "create_library").is_empty());
    app.finish();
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
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    assert_eq!(calls(&app, "create_library").len(), 1);
    app.finish();
}

#[gpui::test]
async fn create_opens_the_new_library(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = welcome(host).await;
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
    assert!(calls(&app, "create_library")[0].contains("Nora, Test computer"));
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_none());
    assert!(app.window.visual.debug_bounds("welcome-create").is_none());
    app.finish();
}

#[gpui::test]
async fn clicking_a_library_opens_it(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(FakeLibrary::new("library-2"))).await;
    app.interaction(
        WorkBudget::discrete("Open a listed library")
            .allow_draws(11, "The open shows its steps, then each of the library's first answers"),
        |window| window.click("open-library-library-2"),
    );
    assert_eq!(calls(&app, "open_library").len(), 1);
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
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
    let mut app = welcome(unreadable_then(library)).await;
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
    assert_eq!(calls(&app, "open_library").len(), 2);
    assert!(!shows(&mut app, "Library locked"));
    app.finish();
}

#[gpui::test]
async fn resize_builds_no_content(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(home_library())).await;
    let reads = app.host.line.calls().len();
    for width in [660., 630.] {
        app.interaction(
            WorkBudget::discrete("Resize the welcome window")
                .allow_draws(1, "GPUI handles one resize notice"),
            |window| window.resize(size(px(width), px(600.))),
        );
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
    assert_eq!(calls(&app, "list_libraries").len(), 3);
    assert!(calls(&app, "library_standing").is_empty());
    app.finish();
}

#[gpui::test]
async fn failed_open_details_names_the_damaged_object(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("damaged-library");
    library.open = Err(BridgeOpenError::Failed {
        error: diagnostic(BridgeErrorCategory::Database, "object 12ab is damaged"),
    });
    let mut app = welcome(FakeBridgeHost::with_library(library)).await;
    app.interaction(
        WorkBudget::discrete("Show why the library did not open")
            .allow_draws(3, "The alert draws its bundled icon when the image decoder delivers it"),
        |window| window.click("library-details"),
    );
    app.window.click("alert-copy");
    let copied = app.window.visual.read_from_clipboard().and_then(|item| item.text());
    assert!(copied.is_some_and(|text| text.contains("object 12ab is damaged")));
    app.finish();
}

#[gpui::test]
async fn retrying_opens_the_busy_library(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("busy-library");
    library.open = Err(BridgeOpenError::Failed {
        error: diagnostic(BridgeErrorCategory::Network, "The fixture is busy"),
    });
    let mut app = welcome(FakeBridgeHost::with_library(library)).await;
    app.interaction(
        WorkBudget::discrete("Retry opening a library")
            .allow_draws(8, "The app shows finding and opening before the retry result"),
        |window| window.click("retry-library"),
    );
    assert_eq!(calls(&app, "open_library").len(), 2);
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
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
    app.interaction(
        WorkBudget::discrete("Open Add library").allow_draws(3, "The menu opens over it"),
        |window| window.click("welcome-add-library"),
    );
    for title in ["Create new library…", "Scan code…", "Enter code…"] {
        assert!(shows(&mut app, title), "{title}");
    }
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
    assert_eq!(calls(&app, "library_standing").len(), 1);
    assert!(calls(&app, "open_library").is_empty());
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
    assert_eq!(calls(&app, "unsent_before_removal").len(), 1);
    assert!(calls(&app, "remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_join_that_resumes_closes_the_removals_question(_cx: &mut TestAppContext) {
    let host = unreadable_then(synced_library());
    host.bootstrap.unfinished_join(invite());
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    host.line.hold("unfinished_joins");
    let mut app = welcome(host).await;
    ask_to_remove(&mut app, "Remove…");
    app.host.line.release("unfinished_joins");
    app.settle().unwrap();
    assert_eq!(calls(&app, "resume_join").len(), 1);
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    app.finish();
}

#[gpui::test]
async fn leaving_the_screen_stops_the_removals_read(_cx: &mut TestAppContext) {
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
    assert!(calls(&app, "remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn confirming_removal_shows_progress_and_removes_the_library(_cx: &mut TestAppContext) {
    let mut library = synced_library();
    library.closing_steps = vec![BridgeClosingProgress {
        step: BridgeClosingStep::DeletingFiles,
        key: "core.library.closing_step.deleting_files".into(),
    }];
    let mut app = welcome(unreadable_then(library)).await;
    ask_to_remove(&mut app, "Remove…");
    app.host.line.hold("remove_library");
    app.interaction(
        WorkBudget::discrete("Confirm the removal")
            .allow_draws(8, "The alert closes and the row shows the removal's steps"),
        |window| window.click("alert-answer-0"),
    );
    assert!(shows(&mut app, "Deleting this device’s files…"), "{:?}", texts(&mut app));
    // The other rows and Add library wait, and the row that runs has no menu.
    assert!(app.window.visual.debug_bounds("library-more-library-2").is_none());
    app.window.click("welcome-add-library");
    app.cx.executor().run_until_parked();
    assert!(!shows(&mut app, "Scan code…"));
    app.host.line.release("remove_library");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    assert_eq!(calls(&app, "remove_library").len(), 1);
    assert_eq!(calls(&app, "list_libraries").len(), 4);
    app.finish();
}

#[gpui::test]
async fn delete_asks_before_deleting(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(home_library())).await;
    ask_to_remove(&mut app, "Delete…");
    assert!(shows(&mut app, "Delete Home\u{a0}library?"), "{:?}", texts(&mut app));
    assert_eq!(calls(&app, "unsent_before_removal").len(), 1);
    assert!(calls(&app, "remove_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn confirming_delete_takes_the_library_out_of_the_list(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(home_library())).await;
    ask_to_remove(&mut app, "Delete…");
    app.interaction(
        WorkBudget::discrete("Delete a library")
            .allow_draws(8, "The removal shows its steps and the list is read again"),
        |window| window.click("alert-answer-0"),
    );
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    assert_eq!(calls(&app, "remove_library").len(), 1);
    app.finish();
}

#[gpui::test]
async fn remove_unopenable_library_warns_of_uncounted_loss(_cx: &mut TestAppContext) {
    let mut library = home_library();
    library.library.state = BridgeLibraryState::Unreadable {
        error: diagnostic(BridgeErrorCategory::Database, "Unreadable settings"),
    };
    let mut app = welcome(unreadable_then(library)).await;
    ask_to_remove(&mut app, "Remove…");
    assert!(shows(&mut app, "Remove Home library from this\u{a0}computer?"));
    assert!(calls(&app, "unsent_before_removal").is_empty());
    assert!(calls(&app, "remove_unopenable_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn confirming_unopenable_removal_takes_the_library_out_of_the_list(_cx: &mut TestAppContext) {
    let mut library = home_library();
    library.library.state = BridgeLibraryState::Unreadable {
        error: diagnostic(BridgeErrorCategory::Database, "Unreadable settings"),
    };
    let mut app = welcome(unreadable_then(library)).await;
    ask_to_remove(&mut app, "Remove…");
    app.interaction(
        WorkBudget::discrete("Remove a library that can't open")
            .allow_draws(8, "The removal shows its steps and the list is read again"),
        |window| window.click("alert-answer-0"),
    );
    assert!(app.window.visual.debug_bounds("library-more-library-2").is_none());
    assert_eq!(calls(&app, "remove_unopenable_library").len(), 1);
    assert!(calls(&app, "open_library").is_empty());
    app.finish();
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
    assert_eq!(calls(&app, "finish_deletion").len(), 1);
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
    assert_eq!(calls(&app, "remove_library").len(), 2);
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
