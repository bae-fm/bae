use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::FakeApp;

#[gpui::test]
async fn close_library_command_returns_to_the_welcome_chooser(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    app.assert_library_shows();
    let before = app.host.line.calls().len();

    app.interaction(budgets::close_library(), |window| window.shortcut("ctrl-shift-w"));

    let calls = app.host.line.calls();
    let names: Vec<_> = calls[before..].iter().map(|call| call.name.as_str()).collect();
    let place = |call| names.iter().position(|name| *name == call).expect("the call is made");
    let (stop, close) = (place("preview_stop"), place("close_library"));
    assert!(stop < close, "the preview stops before the library closes: {names:?}");
    // Then the welcome reads the libraries and what is under way.
    let welcome_reads = ["list_libraries", "unfinished_joins", "unfinished_restores"];
    let mut reads = names[close..].to_vec();
    reads.retain(|name| welcome_reads.contains(name));
    reads.sort_unstable();
    assert_eq!(reads, welcome_reads);
    assert!(app.window.painted_words().iter().any(|words| words == "Your music, everywhere"));
    app.finish();
}
