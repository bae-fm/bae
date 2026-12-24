//! The menu commands on the open library that the app carries out.

use std::path::PathBuf;

use bae_gpui_app_test_support::{HarnessWindow, WindowStep};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::FakeApp;

/// bae over one library, with the menu that `title` names open.
async fn with_menu_open(title: &'static str) -> FakeApp {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    app.counted(budgets::open_main_window_menu(), |app| press(app, title));
    app
}

fn press(app: &mut FakeApp, words: &'static str) {
    app.window.visual.update(|window, cx| WindowStep::Press(words).perform(window, cx));
}

#[gpui::test]
async fn open_library_folder_opens_the_librarys_folder(_cx: &mut TestAppContext) {
    let mut app = with_menu_open("File").await;
    let config = app.host.libraries[0].config.as_ref().expect("the library has its settings");
    let folder = PathBuf::from(&config.library_path);

    app.counted(budgets::open_library_folder(), |app| press(app, "Open library folder"));

    assert_eq!(*app.folders.borrow(), [folder]);
    app.finish();
}

#[gpui::test]
async fn about_bae_opens_settings_on_the_about_page(_cx: &mut TestAppContext) {
    let mut app = with_menu_open("Help").await;
    let before = app.cx.windows();

    app.counted(budgets::about_from_help_menu(), |app| press(app, "About bae"));

    let opened = app.cx.windows().into_iter().find(|window| !before.contains(window));
    let mut settings = HarnessWindow::new(opened.expect("Settings opens"), &app.cx);
    assert!(settings.painted_words().iter().any(|words| words == "Version 0.0-dev"));
    app.finish();
}
