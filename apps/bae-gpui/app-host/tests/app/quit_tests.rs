//! *Quit bae* and the main window's close over an open library, with another window open.

use bae_gpui::RootView;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::{app_shell::with_a_release, FakeApp};

/// bae over `library`, with `show`'s window open beside its main window.
async fn beside(
    library: FakeLibrary,
    show: fn(&mut RootView<FakeBridgeHost>, &mut gpui::Context<RootView<FakeBridgeHost>>),
) -> (FakeApp, HarnessWindow) {
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().expect("the library opens");
    let window = app.open_companion(show);
    (app, window)
}

fn calls(app: &FakeApp, name: &str) -> usize {
    app.host.line.calls().iter().filter(|call| call.name == name).count()
}

#[gpui::test]
async fn quit_bae_saves_playback_once_and_closes_settings(_cx: &mut TestAppContext) {
    let (mut app, _settings) = beside(FakeLibrary::new("quit"), RootView::show_settings).await;

    app.counted(budgets::quit(), |app| app.window.shortcut("ctrl-q"));

    assert!(app.cx.windows().is_empty());
    assert_eq!(calls(&app, "save_playback"), 1);
    assert_eq!(calls(&app, "close_library"), 1);
    app.finish();
}

#[gpui::test]
async fn closing_the_main_window_closes_the_storage_manager(_cx: &mut TestAppContext) {
    // The Storage Manager reads its list and what is selected in it.
    let library = with_a_release(FakeLibrary::new("quit"), "Test Album");
    let (mut app, _storage) = beside(library, RootView::show_storage_manager).await;

    app.counted(budgets::quit(), |app| {
        assert!(!app.window.visual.simulate_close(), "the library closes before the window");
    });

    assert!(app.cx.windows().is_empty());
    assert_eq!(calls(&app, "save_playback"), 1);
    assert_eq!(calls(&app, "close_library"), 1);
    app.finish();
}

#[gpui::test]
async fn closing_settings_leaves_bae_running(_cx: &mut TestAppContext) {
    let (mut app, mut settings) = beside(FakeLibrary::new("kept"), RootView::show_settings).await;

    app.counted(budgets::close_settings(), |_| settings.click("window-close"));

    assert_eq!(app.cx.windows().len(), 1);
    app.assert_library_shows();
    assert_eq!(calls(&app, "close_library"), 0);
    app.finish();
}

#[gpui::test]
async fn a_quit_whose_close_fails_keeps_bae_open_until_the_next_one(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("unclosable");
    library.close =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture could not close"));
    let (mut app, _settings) = beside(library, RootView::show_settings).await;

    app.counted(budgets::quit_that_cannot_close(), |app| app.window.shortcut("ctrl-q"));

    assert_eq!(app.cx.windows().len(), 2, "both windows stay open");
    assert_eq!(app.shown_error_detail().as_deref(), Some("The fixture could not close"));

    // The alert takes the keys until the person answers it.
    app.window.click("alert-answer-0");
    app.settle().unwrap();
    app.counted(budgets::quit(), |app| app.window.shortcut("ctrl-q"));

    assert!(app.cx.windows().is_empty());
    assert_eq!(calls(&app, "close_library"), 1);
    app.finish();
}
