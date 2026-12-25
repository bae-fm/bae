//! The Settings and Storage Manager windows.

use bae_gpui_app_test_support::{HarnessWindow, WindowStep};
use bae_gpui_bae_kit::{
    BridgeCacheLimit, BridgeCacheLimitChoice, BridgeDeviceStorage, BridgeError, BridgeStorageKind,
    BridgeStoragePart,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets as budgets;
use gpui::{px, size, AppContext, TestAppContext, WindowId};

use super::{says, second_library, settings, storage_manager, with_a_release, RELEASE_TITLE};
use crate::FakeApp;

const NO_LIBRARY: &str = "No library loaded";

fn releases_host() -> FakeBridgeHost {
    FakeBridgeHost::with_library(with_a_release(FakeLibrary::new("library-1"), RELEASE_TITLE))
}

/// Does `step` in `window` and waits for the app.
fn step(app: &mut FakeApp, window: &mut HarnessWindow, step: WindowStep) {
    window.visual.update(|window, cx| step.perform(window, cx));
    app.settle().unwrap();
}

fn window_id(window: &mut HarnessWindow) -> WindowId {
    window.visual.update(|window, _| window.window_handle().window_id())
}

fn is_open(app: &FakeApp, window: WindowId) -> bool {
    app.cx.windows().iter().any(|open| open.window_id() == window)
}

/// Cache that *Clear cache* can clear.
fn a_cache() -> BridgeDeviceStorage {
    let limit = BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb20, bytes: 20_000_000_000 };
    BridgeDeviceStorage {
        parts: vec![BridgeStoragePart { kind: BridgeStorageKind::Cache, bytes: 1_800_000_000 }],
        total: 1_800_000_000,
        cache: 1_800_000_000,
        can_clear_cache: true,
        cache_limit: limit,
        cache_limits: vec![limit],
        before_reset: None,
    }
}

/// Asks the app to close the library, and draws the windows before core has answered.
fn close_library(app: &mut FakeApp) {
    app.root.update(&mut app.cx, |root, _, cx| root.close_library(cx)).unwrap();
    app.cx.run_until_parked();
}

#[gpui::test]
async fn a_second_request_brings_the_open_window_to_the_front(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(releases_host()).await;
    app.settle().expect("the library opens");
    let mut storage = storage_manager(&mut app);
    app.window.visual.update(|window, _| window.activate_window());
    app.settle().unwrap();
    assert!(!storage.visual.update(|window, _| window.is_window_active()));
    let windows = app.cx.windows().len();

    app.counted(budgets::companion_activates("Ask for the open Storage Manager"), |app| {
        app.root.update(&mut app.cx, |root, _, cx| root.show_storage_manager(cx)).unwrap();
    });

    assert_eq!(app.cx.windows().len(), windows);
    assert!(storage.visual.update(|window, _| window.is_window_active()));
    app.finish();
}

#[gpui::test]
async fn a_second_request_as_the_window_opens_opens_none(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    let windows = app.cx.windows().len();

    app.counted(budgets::companion_opens("Ask for Settings twice"), |app| {
        app.root
            .update(&mut app.cx, |root, _, cx| {
                root.show_settings(cx);
                root.show_settings(cx);
            })
            .unwrap();
    });

    assert_eq!(app.cx.windows().len(), windows + 1);
    app.finish();
}

#[gpui::test]
async fn a_window_closed_as_it_opens_can_open_again(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(releases_host()).await;
    app.settle().expect("the library opens");
    let before = app.cx.windows();
    app.root.update(&mut app.cx, |root, _, cx| root.show_storage_manager(cx)).unwrap();
    // The window closes after GPUI makes it and before the app hears that it opened.
    while app.cx.windows().len() == before.len() {
        assert!(app.cx.executor().tick(), "the window opens");
    }
    let opened = app.cx.windows().into_iter().find(|window| !before.contains(window)).unwrap();
    app.cx.update_window(opened, |_, window, _| window.remove_window()).unwrap();
    app.settle().unwrap();

    storage_manager(&mut app);
    app.finish();
}

#[gpui::test]
async fn both_windows_follow_a_switch_of_library(_cx: &mut TestAppContext) {
    let mut host =
        FakeBridgeHost::with_library(with_a_release(FakeLibrary::new("library-1"), RELEASE_TITLE));
    host.libraries.push(std::sync::Arc::new(with_a_release(second_library(), "Second Release")));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    let mut settings = settings(&mut app);
    let mut storage = storage_manager(&mut app);
    settings.click("settings-pane-1");
    app.settle().unwrap();
    assert!(says(&mut storage, RELEASE_TITLE));

    app.counted(budgets::library_replaced("Switch with both windows open"), |app| {
        app.switch_library("library-2");
    });

    assert!(!says(&mut storage, RELEASE_TITLE));
    assert!(says(&mut storage, "Second Release"));
    assert!(says(&mut settings, "Appearance"));
    assert!(!says(&mut settings, "Library folder"), "the new library's page is Appearance");
    settings.click("settings-pane-1");
    app.settle().unwrap();
    assert!(says(&mut settings, "Second Home"));
    app.finish();
}

#[gpui::test]
async fn both_windows_say_no_library_as_it_starts_to_close(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(releases_host()).await;
    app.settle().expect("the library opens");
    let mut settings = settings(&mut app);
    let mut storage = storage_manager(&mut app);
    // The library closes once its reads have ended.
    app.host.line.hold("subscribe_members_view.cancel");

    close_library(&mut app);

    assert!(app.host.line.call_count("close_library") == 0);
    assert!(says(&mut settings, NO_LIBRARY));
    assert!(says(&mut storage, NO_LIBRARY));
    app.host.line.release("subscribe_members_view.cancel");
    app.settle().unwrap();
    assert!(app.host.line.call_count("close_library") > 0);
    app.finish();
}

#[gpui::test]
async fn a_write_that_fails_during_the_close_shows_in_settings(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("library-1");
    library.publish_device_storage(Ok(a_cache()));
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().expect("the library opens");
    let mut settings = settings(&mut app);
    settings.click("settings-pane-4");
    app.settle().unwrap();
    let refusal = BridgeError::config("Test refusal");
    app.host.line.refuse_next("clear_cache", refusal);
    app.host.line.hold("clear_cache");
    settings.click("settings-clear-cache");
    app.cx.run_until_parked();

    close_library(&mut app);
    assert!(says(&mut settings, NO_LIBRARY));
    app.host.line.release("clear_cache");
    app.settle().unwrap();

    let window = window_id(&mut settings);
    let shown = app.cx.read(|cx| {
        let root = app.root.read(cx).unwrap();
        root.shown_error(window, cx).and_then(|error| error.detail.clone())
    });
    assert_eq!(shown.as_deref(), Some("Test refusal"));
    app.finish();
}

/// Whether the app reads the storage list's rows or its count.
fn reads_the_storage_list(app: &FakeApp) -> bool {
    let open = app.host.line.snapshot().open_reads;
    open.iter().any(|read| read.subscription.arguments.starts_with("StorageListRequest"))
}

#[gpui::test]
async fn a_closed_storage_manager_reads_no_list(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(releases_host()).await;
    app.settle().expect("the library opens");
    let mut storage = storage_manager(&mut app);
    assert!(reads_the_storage_list(&app));

    app.counted(budgets::companion_closes("Close the Storage Manager"), |_| {
        storage.shortcut("ctrl-w");
    });

    assert!(!reads_the_storage_list(&app));
    app.finish();
}

#[gpui::test]
async fn edit_formats_opens_settings_on_save_as_and_keeps_its_sheet(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(releases_host()).await;
    app.settle().expect("the library opens");
    let mut storage = storage_manager(&mut app);
    step(&mut app, &mut storage, WindowStep::MenuPress(RELEASE_TITLE));
    step(&mut app, &mut storage, WindowStep::Press("Save as…"));
    let formats = budgets::WorkBudget::discrete("Open the formats")
        .allow_draws(3, "GPUI draws the press, the release and each answer");
    app.counted(formats, |_| storage.click("save-format"));
    let windows = app.cx.windows();

    app.counted(budgets::companion_opens("Choose Edit formats"), |app| {
        step(app, &mut storage, WindowStep::Press("Edit formats…"));
    });

    let mut opened = app.cx.windows();
    opened.retain(|window| !windows.contains(window));
    assert_eq!(opened.len(), 1, "Settings opens");
    let mut settings = HarnessWindow::new(opened[0], &app.cx);
    assert!(says(&mut settings, "Formats"));
    assert!(storage.visual.debug_bounds("release-save-continue").is_some());
    // Cancelling the sheet saves nothing.
    let cancel = budgets::WorkBudget::discrete("Cancel the sheet");
    app.counted(cancel, |_| storage.click("release-save-cancel"));
    assert!(app.host.line.arguments("enqueue_release_save").is_empty());
    assert!(app.host.line.arguments("enqueue_export").is_empty());
    app.finish();
}

/// Resizes the Storage Manager, closes it with `close` before its debounced save, and opens it
/// again at the same size.
async fn closed_window_saves_its_place(close: impl FnOnce(&mut HarnessWindow)) {
    let mut app = FakeApp::open(releases_host()).await;
    app.settle().expect("the library opens");
    let mut storage = storage_manager(&mut app);
    let resized = size(px(1000.), px(640.));
    storage.visual.simulate_resize(resized);
    let window = window_id(&mut storage);

    close(&mut storage);
    app.cx.run_until_parked();
    app.settle().unwrap();
    assert!(!is_open(&app, window), "the window closed");

    let mut again = app.open_companion(bae_gpui::RootView::show_storage_manager);
    assert_eq!(again.visual.update(|window, _| window.viewport_size()), resized);
    app.finish();
}

#[gpui::test]
async fn a_window_closed_by_its_caption_saves_its_place(_cx: &mut TestAppContext) {
    closed_window_saves_its_place(|storage| storage.click("window-close")).await;
}

#[gpui::test]
async fn a_window_closed_by_ctrl_w_saves_its_place(_cx: &mut TestAppContext) {
    closed_window_saves_its_place(|storage| storage.shortcut("ctrl-w")).await;
}

#[gpui::test]
async fn a_window_closed_by_the_desktop_saves_its_place(_cx: &mut TestAppContext) {
    closed_window_saves_its_place(|storage| {
        assert!(storage.visual.simulate_close(), "the window may close");
        storage.visual.update(|window, _| window.remove_window());
    })
    .await;
}
