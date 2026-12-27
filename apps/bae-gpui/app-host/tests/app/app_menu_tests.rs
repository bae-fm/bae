//! The menu commands on the open library that the app carries out.

use std::{path::PathBuf, sync::Arc};

use bae_gpui_app_test_support::{HarnessWindow, WindowStep};
use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_services::file_manager::FileManagerError;
use bae_gpui_work_budgets as budgets;
use gpui::{Modifiers, TestAppContext, WindowAppearance};

use crate::FakeApp;

/// bae over one library, with the menu that `title` names open.
async fn with_menu_open(title: &'static str) -> FakeApp {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    app.counted(budgets::open_main_window_menu(), |app| press(app, title));
    app
}

/// Clicks the first words the main window paints that are `words`.
pub(crate) fn press(app: &mut FakeApp, words: &'static str) {
    app.window.visual.update(|window, cx| WindowStep::Press(words).perform(window, cx));
}

#[gpui::test]
async fn a_hover_over_a_button_draws_the_menu_bar_no_further(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    let button = app.window.visual.debug_bounds("avatar-button").expect("the button shows");
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);

    app.interaction(budgets::hover_main_window_button(), |window| {
        window.visual.simulate_mouse_move(button.center(), None, Modifiers::none());
    });

    let hover = theme.color(GpuiThemeColor::HOVER).into();
    assert!(app.window.paints_fill(button, hover), "the hover draws the window");
    app.finish();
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
async fn a_library_folder_that_does_not_open_from_the_file_menu_shows_why(
    _cx: &mut TestAppContext,
) {
    let mut app = with_menu_open("File").await;
    app.folder_answer.set(Err(FileManagerError::Failed));
    app.window.activate_accessibility();
    app.settle().expect("the window settles");
    let config = app.host.libraries[0].config.as_ref().expect("the library has its settings");
    let folder = PathBuf::from(&config.library_path);

    app.counted(budgets::open_library_folder_refused(), |app| press(app, "Open library folder"));

    assert_eq!(*app.folders.borrow(), [folder]);
    assert_eq!(
        app.window.alert_message().as_deref(),
        Some("Could not show the folder in the file manager.")
    );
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

#[gpui::test]
async fn a_command_pressed_while_a_switch_runs_reaches_no_library_that_has_gone(
    _cx: &mut TestAppContext,
) {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    let config = app.host.libraries[1].config.as_ref().expect("the library has its settings");
    let second = PathBuf::from(&config.library_path);

    let budget = budgets::switch_from_main_window()
        .allow_draws(11, "A switch's draws, and one for the key pressed while it runs");
    app.counted(budget, |app| {
        app.host.line.hold("open_library");
        app.switch_library("library-2");
        app.cx.run_until_parked();
        // The next library's opening shows, whose menu bar has the library's commands off.
        app.window.shortcut("ctrl-shift-w");
        app.host.line.release("open_library");
    });
    app.counted(budgets::open_main_window_menu(), |app| press(app, "File"));
    app.counted(budgets::open_library_folder(), |app| press(app, "Open library folder"));

    app.assert_library_shows();
    assert_eq!(*app.folders.borrow(), [second]);
    app.finish();
}
