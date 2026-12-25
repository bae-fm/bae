//! *New library…* and *Enter code…*, in a sheet over the open library's window and in the welcome.

use std::sync::Arc;

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::FakeApp;

async fn launched(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    app
}

fn press(app: &mut FakeApp, words: &'static str) {
    app.window.visual.update(|window, cx| WindowStep::Press(words).perform(window, cx));
    app.settle().unwrap();
}

fn sheet_is_open(app: &mut FakeApp) -> bool {
    app.window.visual.debug_bounds("sheet").is_some()
}

#[gpui::test]
async fn new_library_over_an_open_library_shows_the_new_librarys_empty_grid(
    _cx: &mut TestAppContext,
) {
    let host = FakeBridgeHost::device_with_a_library();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = launched(host).await;

    app.interaction(budgets::add_library_sheet_opens(), |window| window.shortcut("ctrl-shift-n"));
    assert!(sheet_is_open(&mut app));
    press(&mut app, "Add library…");
    press(&mut app, "Create new library…");
    app.window.type_text("Nora");
    app.settle().unwrap();
    app.interaction(budgets::create_library_from_sheet(), |window| {
        window.click("welcome-create-confirm")
    });

    assert!(!sheet_is_open(&mut app));
    app.assert_library_shows();
    assert!(app.window.painted_words().iter().any(|words| words == "No albums"));
    app.finish();
}

#[gpui::test]
async fn escape_leaves_the_sheet_open_while_the_library_is_created(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::device_with_a_library();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = launched(host).await;
    app.interaction(budgets::add_library_sheet_opens(), |window| window.shortcut("ctrl-shift-n"));
    press(&mut app, "Add library…");
    press(&mut app, "Create new library…");
    app.window.type_text("Nora");
    app.host.line.hold("create_library");
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();

    app.interaction(
        budgets::WorkBudget::discrete("Press Escape while the library is created"),
        |window| window.shortcut("escape"),
    );

    assert!(sheet_is_open(&mut app));
    app.host.line.release("create_library");
    app.settle().unwrap();
    assert!(!sheet_is_open(&mut app));
    app.assert_library_shows();
    app.finish();
}

#[gpui::test]
async fn the_sheet_offers_no_removal_of_the_open_library(_cx: &mut TestAppContext) {
    let mut app = launched(FakeBridgeHost::device_with_a_library()).await;
    app.interaction(budgets::add_library_sheet_opens(), |window| window.shortcut("ctrl-shift-n"));

    app.counted(budgets::open_main_window_menu(), |app| {
        app.window.visual.update(|window, cx| WindowStep::Click("More").perform(window, cx));
    });

    let words = app.window.painted_words();
    assert!(words.iter().any(|words| words == "Details…"), "{words:?}");
    assert!(!words.iter().any(|words| words.starts_with("Delete")), "{words:?}");
    assert!(!words.iter().any(|words| words.starts_with("Remove")), "{words:?}");
    app.finish();
}

#[gpui::test]
async fn a_cancelled_sheet_stays_closed(_cx: &mut TestAppContext) {
    let mut app = launched(FakeBridgeHost::device_with_a_library()).await;
    app.interaction(budgets::add_library_sheet_opens(), |window| window.shortcut("ctrl-shift-n"));

    app.interaction(budgets::add_library_sheet_closes(), |window| window.shortcut("escape"));

    assert!(!sheet_is_open(&mut app));
    app.assert_library_shows();
    app.finish();
}

#[gpui::test]
async fn enter_code_over_an_open_library_starts_in_the_sheet(_cx: &mut TestAppContext) {
    let mut app = launched(FakeBridgeHost::device_with_a_library()).await;
    press(&mut app, "File");

    app.counted(budgets::add_library_sheet_opens(), |app| press(app, "Enter code…"));

    assert!(sheet_is_open(&mut app));
    assert!(app.window.visual.debug_bounds("welcome-code-cancel").is_some());
    app.finish();
}

#[gpui::test]
async fn enter_code_with_no_library_open_starts_in_the_welcome(_cx: &mut TestAppContext) {
    let mut app = launched(FakeBridgeHost::device_with_a_library()).await;
    app.counted(budgets::close_library(), |app| app.window.shortcut("ctrl-shift-w"));
    press(&mut app, "File");

    app.counted(budgets::add_library_from_welcome(), |app| press(app, "Enter code…"));

    assert!(app.window.visual.debug_bounds("welcome-code-cancel").is_some());
    app.finish();
}
