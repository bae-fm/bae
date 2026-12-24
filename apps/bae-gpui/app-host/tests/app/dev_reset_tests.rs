use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::FakeApp;

const PROFILE: &str = "/profiles/dev.toml";

/// The arguments of each call of `name`, in order.
fn called(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls().into_iter();
    calls.filter(|call| call.name == name).map(|call| call.arguments).collect()
}

#[gpui::test]
async fn a_dev_reset_launch_opens_the_library_it_makes(_cx: &mut TestAppContext) {
    // No work budget: the reset runs at launch, with no input.
    let host = FakeBridgeHost::with_library(FakeLibrary::new("made"));
    host.bootstrap.answer_dev_reset(Ok("made".into()));
    host.line.hold("dev_reset");
    let mut app = FakeApp::open_dev_reset(host, PROFILE).await;
    app.window.activate_accessibility();
    app.cx.run_until_parked();
    assert!(app.window.tree().to_string().contains("Setting up the library…"));
    assert!(called(&app, "open_library").is_empty());

    app.host.line.release("dev_reset");
    app.settle().unwrap();
    assert_eq!(called(&app, "dev_reset"), [format!("{PROFILE}, Test computer")]);
    assert_eq!(called(&app, "open_library"), ["made, false"]);
    // The reset replaces the launch's read of the libraries, which it removes.
    assert!(called(&app, "unfinished_removal").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_failed_dev_reset_shows_why_on_the_welcome(_cx: &mut TestAppContext) {
    // No work budget: the failure shows at launch, with no input.
    let host = FakeBridgeHost::with_library(FakeLibrary::new("kept"));
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Config, "an open profile file");
    host.bootstrap.answer_dev_reset(Err(failure));
    let mut app = FakeApp::open_dev_reset(host, PROFILE).await;
    app.settle().unwrap();

    let painted: Vec<_> = app.window.painted_texts().into_iter().map(|(text, _)| text).collect();
    let advice = "Nothing after the failed step ran. Fix what the error names, then \
                  launch bae with --dev-reset again.";
    assert!(painted.iter().any(|text| text == "Dev reset failed"), "{painted:?}");
    assert!(painted.iter().any(|text| text == advice), "{painted:?}");
    assert!(app.window.visual.debug_bounds("open-library-kept").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_none());
    assert!(called(&app, "open_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_close_during_a_dev_reset_opens_no_library(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("made"));
    host.bootstrap.answer_dev_reset(Ok("made".into()));
    host.line.hold("dev_reset");
    let mut app = FakeApp::open_dev_reset(host, PROFILE).await;
    app.cx.run_until_parked();
    // The launch's reset still runs, so the count starts with the close.
    app.take_work();

    assert!(!app.window.visual.simulate_close(), "the reset ends before the window closes");
    app.host.line.release("dev_reset");
    app.settle().unwrap();
    WorkBudget::discrete("Close the window during a dev reset")
        .check(&app.take_work())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(app.cx.windows().is_empty());
    assert!(called(&app, "open_library").is_empty());
    app.finish();
}
