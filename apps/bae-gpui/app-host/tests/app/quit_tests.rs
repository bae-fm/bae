//! *Quit bae* and the main window's close over an open library, with another window open.

use std::sync::Arc;

use bae_gpui::RootView;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_reset_words, BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeLibraryState,
    BridgeStoredAt,
};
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

#[gpui::test]
async fn quit_bae_saves_playback_once_and_closes_settings(_cx: &mut TestAppContext) {
    let (mut app, _settings) = beside(FakeLibrary::new("quit"), RootView::show_settings).await;

    app.counted(budgets::quit(), |app| app.window.shortcut("ctrl-q"));

    assert!(app.cx.windows().is_empty());
    assert_eq!(app.host.line.call_count("save_playback"), 1);
    assert_eq!(app.host.line.call_count("close_library"), 1);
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
    assert_eq!(app.host.line.call_count("save_playback"), 1);
    assert_eq!(app.host.line.call_count("close_library"), 1);
    app.finish();
}

#[gpui::test]
async fn closing_settings_leaves_bae_running(_cx: &mut TestAppContext) {
    let (mut app, mut settings) = beside(FakeLibrary::new("kept"), RootView::show_settings).await;

    app.counted(budgets::close_settings(), |_| settings.click("window-close"));

    assert_eq!(app.cx.windows().len(), 1);
    app.assert_library_shows();
    assert_eq!(app.host.line.call_count("close_library"), 0);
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
    assert_eq!(app.host.line.call_count("close_library"), 1);
    app.finish();
}

/// The error of a close or a sign-in that fails.
fn failure(category: BridgeErrorCategory) -> BridgeError {
    BridgeError::diagnostic(category, "The fixture failed")
}

/// A computer whose first library is `first`, and whose library-2 stands as `state` says.
fn beside_library_2(first: Option<FakeLibrary>, state: BridgeLibraryState) -> FakeBridgeHost {
    let mut stopped = FakeLibrary::new("library-2");
    stopped.library.state = state;
    let mut host = FakeBridgeHost::empty_device();
    host.libraries.extend(first.into_iter().chain([stopped]).map(Arc::new));
    host
}

/// A computer whose first library is `first`, and whose library-2 has a restore that core runs
/// once bae opens it.
fn with_a_restore_to_finish(first: Option<FakeLibrary>) -> FakeBridgeHost {
    let line_key = "core.error.replacement_unfinished.restore".into();
    let host = beside_library_2(first, BridgeLibraryState::RestoreUnfinished { line_key });
    host.line.hold("finish_restore");
    host
}

/// bae over `host` once core finishes a restore that the test holds, which `start` begins.
async fn finishing_a_restore(host: FakeBridgeHost, start: impl FnOnce(&mut FakeApp)) -> FakeApp {
    let mut app = FakeApp::open(host).await;
    app.hand_on_answers();
    start(&mut app);
    app.hand_on_answers();
    assert_eq!(app.host.line.call_count("finish_restore"), 1);
    app
}

/// bae has quit while core finishes a restore. Core heard no cancel, which would give the restore
/// up.
fn assert_left_the_restore(app: &FakeApp) {
    assert!(app.cx.windows().is_empty(), "the quit waits for no restore");
    assert!(!app.host.bootstrap.finishing_was_cancelled());
}

#[gpui::test]
async fn a_quit_while_bae_starts_leaves_the_restore_it_finishes(_cx: &mut TestAppContext) {
    let mut app = finishing_a_restore(with_a_restore_to_finish(None), |_| {}).await;
    app.window.shortcut("ctrl-q");
    app.settle().unwrap();
    assert_left_the_restore(&app);
    app.finish();
}

#[gpui::test]
async fn a_window_closed_as_bae_finds_the_libraries_leaves_the_restore_that_follows(
    _cx: &mut TestAppContext,
) {
    let host = with_a_restore_to_finish(None);
    host.line.hold("start_app");
    let mut app = FakeApp::open(host).await;
    app.hand_on_answers();
    assert_eq!(app.host.line.call_count("start_app"), 1);
    app.window.shortcut("ctrl-q");
    assert!(app.cx.windows().is_empty(), "the window closes before core finds the libraries");
    assert_eq!(app.host.line.call_count("finish_restore"), 0);

    app.host.line.release("start_app");
    // The released window's wait for the start ends, or the app doesn't settle.
    app.settle().unwrap();
    assert_eq!(app.host.line.call_count("finish_restore"), 1);
    assert_left_the_restore(&app);
    app.finish();
}

#[gpui::test]
async fn a_quit_as_a_library_opens_leaves_the_restore_that_follows(_cx: &mut TestAppContext) {
    let host = with_a_restore_to_finish(None);
    host.line.hold("open_library");
    let mut app = FakeApp::open(host).await;
    app.hand_on_answers();
    app.window.shortcut("ctrl-q");
    app.hand_on_answers();
    assert_eq!(app.host.line.call_count("finish_restore"), 0);

    app.host.line.release("open_library");
    app.settle().unwrap();
    assert_eq!(app.host.line.call_count("finish_restore"), 1);
    assert_left_the_restore(&app);
    app.finish();
}

#[gpui::test]
async fn a_quit_during_a_switch_leaves_the_restore_it_finishes(_cx: &mut TestAppContext) {
    let host = with_a_restore_to_finish(Some(FakeLibrary::new("library-1")));
    let mut app = finishing_a_restore(host, |app| app.switch_library("library-2")).await;
    app.window.shortcut("ctrl-q");
    app.settle().unwrap();
    assert_left_the_restore(&app);
    assert_eq!(app.host.line.call_count("close_library"), 1);
    app.finish();
}

#[gpui::test]
async fn a_quit_whose_close_fails_gives_up_the_restore_it_left(_cx: &mut TestAppContext) {
    let mut first = FakeLibrary::new("library-1");
    first.close = Err(failure(BridgeErrorCategory::Internal));
    let host = with_a_restore_to_finish(Some(first));
    let mut app = finishing_a_restore(host, |app| app.switch_library("library-2")).await;
    app.window.shortcut("ctrl-q");
    app.hand_on_answers();

    assert_eq!(app.cx.windows().len(), 1, "bae stays open");
    assert!(app.host.bootstrap.finishing_was_cancelled());
    app.host.bootstrap.answer(Err(BridgeError::Cancelled));
    app.host.line.release("finish_restore");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn a_quit_does_not_wait_for_the_sign_in_of_a_reset(_cx: &mut TestAppContext) {
    let from = BridgeStoredAt::Cloud;
    let line = bridge_reset_words(from.clone()).unfinished;
    let state = BridgeLibraryState::ResetUnfinished { from, line };
    let host = beside_library_2(Some(FakeLibrary::new("library-1")), state);
    let provider = BridgeCloudProvider::Dropbox;
    host.bootstrap.answer(Err(failure(BridgeErrorCategory::SignedOut { provider })));
    host.line.hold("finish_reset_signed_in");
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    app.switch_library("library-2");
    app.settle().unwrap();
    app.window.click("reset-sign-in");
    app.hand_on_answers();
    assert_eq!(app.host.line.call_count("finish_reset_signed_in"), 1);

    app.window.shortcut("ctrl-q");
    app.settle().unwrap();

    assert!(app.cx.windows().is_empty(), "the quit waits for no sign-in");
    assert_eq!(app.host.line.call_count("close_library"), 1);
    app.finish();
}
