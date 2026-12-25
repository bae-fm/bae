use bae_gpui::WelcomeWindow;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::{app_menu_tests::press, FakeApp};

#[gpui::test]
async fn close_library_command_returns_to_the_welcome_chooser(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    app.assert_library_shows();
    let before = app.host.line.calls().len();

    app.counted(budgets::open_main_window_menu(), |app| press(app, "File"));
    app.counted(budgets::close_library(), |app| press(app, "Close library"));

    let calls = app.host.line.calls();
    // Left out, as the Mac's fake records neither: the closing screen's read of its steps,
    // and the end of a read, as `….cancel`.
    let steps = ["closing", "feed_closing_steps", "feed_closing_steps.next"];
    let names = calls[before..].iter().map(|call| call.name.as_str());
    let names = names.filter(|name| !name.ends_with(".cancel") && !steps.contains(name));
    let mut names: Vec<_> = names.collect();
    // The welcome reads the libraries and what is under way in no set order.
    if let Some(reads) = names.get_mut(2..) {
        reads.sort_unstable();
    }
    let expected = [
        "preview_stop",
        "close_library",
        "list_libraries",
        "unfinished_joins",
        "unfinished_restores",
    ];
    assert_eq!(names, expected);
    let size = app.window.visual.update(|window, _| window.viewport_size());
    assert_eq!(size, WelcomeWindow::SIZE);
    assert!(app.window.painted_words().iter().any(|words| words == "Your music, everywhere"));
    app.finish();
}
