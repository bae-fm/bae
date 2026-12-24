//! The menu bar of the screens that show no library.

use std::sync::Arc;

use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::FakeApp;

fn calls(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls();
    calls.into_iter().filter(|call| call.name == name).map(|call| call.arguments).collect()
}

#[gpui::test]
async fn activation_during_the_launch_read_still_opens_the_first_library(_cx: &mut TestAppContext) {
    // No work budget: the launch's screens show with no input.
    let host = FakeBridgeHost::device_with_a_library();
    host.line.hold("list_libraries");
    let mut app = FakeApp::open(host).await;
    // The launch goes on to read the libraries, after the menu bar's read.
    assert!(app.host.line.hand_on("unfinished_removal"));
    app.cx.run_until_parked();
    let launch_reads = calls(&app, "list_libraries").len();
    assert_eq!(launch_reads, 2, "the menu bar reads, and so does the launch");

    app.window.visual.deactivate_window();
    app.cx.run_until_parked();
    app.window.visual.update(|window, _| window.activate_window());
    app.cx.run_until_parked();
    assert_eq!(calls(&app, "list_libraries").len(), launch_reads + 1, "the menu bar reads");
    app.host.line.release("list_libraries");
    app.settle().expect("the library opens");

    app.assert_library_shows();
    app.finish();
}

#[gpui::test]
async fn welcome_menu_bar_opens_a_listed_library_with_the_library_commands_off(
    _cx: &mut TestAppContext,
) {
    let mut host = FakeBridgeHost::device_with_a_library();
    let mut second = FakeLibrary::new("library-2");
    second.library.name = Some("Second Home".into());
    host.libraries.push(Arc::new(second));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    app.counted(budgets::close_library(), |app| app.window.shortcut("ctrl-shift-w"));
    let opens = calls(&app, "open_library").len();

    // *Close library* and *Import folder…* are off, so their keys do nothing.
    app.window.shortcut("ctrl-shift-w");
    app.window.shortcut("ctrl-i");
    app.settle().unwrap();
    assert_eq!(calls(&app, "close_library").len(), 1);

    app.interaction(budgets::open_listed_library_from_welcome(), |window| {
        window.shortcut("ctrl-shift-2")
    });

    app.assert_library_shows();
    let opened = calls(&app, "open_library");
    assert_eq!(opened.len(), opens + 1);
    assert!(opened[opens].starts_with("library-2, "), "{opened:?}");
    app.finish();
}
