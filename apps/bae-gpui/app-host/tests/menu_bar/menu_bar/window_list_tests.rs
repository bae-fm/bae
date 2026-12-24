//! The *Window* menu's lines for the app's open windows.

use bae_gpui::{CompanionPlacement, CompanionWindow};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, EmptyView, TestAppContext};

use super::{handlers, open_menu_bar, Handled};
use crate::{test_strings::english, FakeApp};

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test uses a temporary device preferences directory"
)]
async fn the_window_menu_lists_a_companion_window(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let directory = tempfile::tempdir().unwrap();
    let (options, placement, warnings) = app.cx.update(|cx| {
        let role = CompanionWindow::StorageManager;
        CompanionPlacement::prepare(role, directory.path(), None, &english(), cx).unwrap()
    });
    assert!(warnings.is_empty(), "{warnings:?}");
    let opening = app.cx.update(|cx| cx.open_window(options, |_, cx| cx.new(|_| EmptyView)));
    app.cx.run_until_parked();
    let companion = opening.await.unwrap();
    let autosave = app.cx.update(|cx| {
        let observe = companion.update(cx, |_, window, cx| {
            placement.observe(window, cx, |error, _, _| panic!("{error}"))
        });
        observe.unwrap()
    });
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;

    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| {
        menu.input.click("menu-title-5")
    });
    assert!(menu.input.painted_words().iter().any(|words| words == "Storage Manager"));

    app.cx.update(|cx| companion.update(cx, |_, window, _| window.remove_window())).unwrap();
    drop(autosave);
    app.finish();
}
