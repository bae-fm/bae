use std::{ffi::OsString, path::Path};

use bae_gpui::{instance::OpenRequest, RootView};
use bae_gpui_bae_kit::{appearance_preferences::GpuiAppearancePreferences, BridgeError};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

use crate::fake_app::FakeApp;

#[expect(clippy::disallowed_methods, reason = "the test names folders outside any library")]
fn launch(directory: &Path) -> OpenRequest {
    for name in ["First", "Second"] {
        std::fs::create_dir(directory.join(name)).unwrap();
    }
    std::fs::write(directory.join("notes.txt"), []).unwrap();
    let arguments = ["First", "Second", "notes.txt"].map(OsString::from);
    OpenRequest::from_launch(directory.to_owned(), arguments)
}

fn added(app: &FakeApp) -> usize {
    app.host.line.calls().iter().filter(|call| call.name == "add_watched_folder").count()
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the test names folders outside any library")]
async fn incoming_folders_use_current_library(_cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let mut host = FakeBridgeHost::with_library(FakeLibrary::new("first"));
    host.libraries.push(std::sync::Arc::new(FakeLibrary::new("replacement")));
    let mut app = FakeApp::open(host).await;

    // A launch that arrives while its library opens waits for the library. It
    // has no work budget: the window's draws then are the library's opening.
    app.receive_open(launch(directory.path()));
    assert_eq!(added(&app), 0);
    app.settle().unwrap();
    assert_eq!(added(&app), 2);

    let budget = WorkBudget::discrete("Switch libraries").allow_draws(
        4,
        "The window draws as one library closes, as the other opens and as its profile arrives",
    );
    app.counted(budget, |app| app.switch_library("replacement"));
    assert_eq!(added(&app), 2);
    app.finish();
}

#[gpui::test]
async fn incoming_folders_need_an_open_library(_cx: &mut TestAppContext) {
    ask_to_open_folders_with_no_library(FakeBridgeHost::empty_device()).await;
}

#[gpui::test]
async fn incoming_folders_are_answered_after_a_cancelled_listing(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::empty_device();
    host.discovery = Err(BridgeError::Cancelled);
    ask_to_open_folders_with_no_library(host).await;
}

#[expect(clippy::disallowed_methods, reason = "the test names folders outside any library")]
async fn ask_to_open_folders_with_no_library(host: FakeBridgeHost) {
    let directory = tempfile::tempdir().unwrap();
    let mut app = FakeApp::open(host).await;
    let preferences = GpuiAppearancePreferences::open(directory.path()).unwrap();
    app.cx.update(|cx| cx.set_global(preferences));
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Say to open a library"), |app| {
        app.receive_open(launch(directory.path()))
    });
    assert_eq!(added(&app), 0);
    let notice = app
        .cx
        .windows()
        .into_iter()
        .find(|window| window.downcast::<RootView<FakeBridgeHost>>().is_none())
        .expect("a notice says to open a library");
    app.counted(WorkBudget::discrete("Close the notice"), |app| {
        app.cx.update_window(notice, |_, window, _| window.remove_window()).unwrap();
    });
    app.finish();
}

#[gpui::test]
async fn each_address_of_a_launch_is_reported(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("first"));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    app.window.activate_accessibility();
    app.settle().unwrap();
    let addresses = ["https://example.com/first", "https://example.com/second"].map(OsString::from);
    let request = OpenRequest::from_launch("/home/listener".into(), addresses);

    app.counted(WorkBudget::discrete("Report the addresses"), |app| app.receive_open(request));
    assert_eq!(
        app.window.alert_message().as_deref(),
        Some("https://example.com/first is not a folder on this computer.")
    );
    app.interaction(WorkBudget::discrete("Show the next error"), |window| {
        window.click("alert-answer-0")
    });
    assert_eq!(
        app.window.alert_message().as_deref(),
        Some("https://example.com/second is not a folder on this computer.")
    );
    app.interaction(WorkBudget::discrete("Dismiss the last error"), |window| {
        window.click("alert-answer-0")
    });
    assert_eq!(app.window.alert_message(), None);
    app.finish();
}
