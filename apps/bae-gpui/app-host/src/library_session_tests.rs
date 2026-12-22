use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeOpenError};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_services::file_panels::FilePanel;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::FakeApp;

#[gpui::test]
async fn library_session_shows_a_failed_close_after_a_cancelled_seed(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("failed-seed");
    library.seed = Err(BridgeError::Cancelled);
    library.close =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture could not close"));
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("library-details").is_some());
    app.finish();
}

async fn discovery_failure_window() -> FakeApp {
    let mut host = FakeBridgeHost::empty_device();
    host.discovery = Err(BridgeError::diagnostic(
        BridgeErrorCategory::Network,
        "The fixture refused the request",
    ));
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

#[gpui::test]
async fn library_session_opens_discovery_details(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    let details =
        app.window.visual.debug_bounds("library-details").expect("the notice offers Details");
    let retry = app.window.visual.debug_bounds("retry-library").expect("the notice offers Retry");
    assert!(app.window.visual.debug_bounds("alert-causes").is_none());
    app.interaction(
        WorkBudget::discrete("Show library error details")
            .allow_draws(3, "The alert draws its bundled icon when the image decoder delivers it"),
        |window| window.click("library-details"),
    );
    assert!(app.window.visual.debug_bounds("alert-causes").is_some());
    assert_eq!(app.window.visual.debug_bounds("library-details"), Some(details));
    assert_eq!(app.window.visual.debug_bounds("retry-library"), Some(retry));
    app.finish();
}

#[gpui::test]
async fn library_session_copies_discovery_details(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    app.window.click("library-details");
    app.interaction(WorkBudget::discrete("Copy library error details"), |window| {
        window.click("alert-copy");
    });
    assert!(app.window.visual.debug_bounds("alert-causes").is_some());
    assert_eq!(
        app.window.visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("The fixture refused the request")
    );
    app.finish();
}

#[gpui::test]
async fn library_session_dismisses_discovery_details(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    app.window.click("library-details");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("alert-causes").is_some());
    app.interaction(WorkBudget::discrete("Dismiss library error details"), |window| {
        window.click("dismiss-library-details");
    });
    assert!(app.window.visual.debug_bounds("alert-causes").is_none());
    assert!(app.window.visual.debug_bounds("library-details").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    app.finish();
}

#[gpui::test]
async fn library_session_retries_discovery(_cx: &mut TestAppContext) {
    let mut app = discovery_failure_window().await;
    app.interaction(
        WorkBudget::discrete("Retry finding libraries")
            .allow_draws(3, "The finding indicator appears before the retry result"),
        |window| window.click("retry-library"),
    );
    assert!(app.window.visual.debug_bounds("library-details").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    let calls = app.host.line.calls();
    let names: Vec<_> = calls.iter().map(|call| call.name.as_str()).collect();
    assert_eq!(
        names,
        ["unfinished_removal", "list_libraries", "unfinished_removal", "list_libraries"]
    );
    app.finish();
}

#[gpui::test]
async fn library_session_retries_a_locked_open_by_id(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("locked-library");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("library-locked-title").is_some());
    app.interaction(
        WorkBudget::discrete("Retry opening a locked library")
            .allow_draws(4, "The app shows finding and opening before the retry result"),
        |window| window.click("retry-library"),
    );
    assert!(app.window.visual.debug_bounds("library-locked-title").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    assert!(app.window.visual.debug_bounds("library-details").is_none());
    let calls = app.host.line.calls();
    let opens: Vec<_> = calls.iter().filter(|call| call.name == "open_library").collect();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[0], opens[1]);
    app.finish();
}

#[gpui::test]
async fn library_session_drops_a_picker_request_when_switching(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    app.cx.update(|cx| {
        app.root
            .update(cx, |root, _, cx| {
                root.open_library_file_panel(
                    FilePanel::directory(None),
                    |_, _, _| {
                        panic!("A picker completed for the previous library");
                    },
                    cx,
                )
                .expect("the first library has a picker session")
                .unwrap();
                root.switch_library("library-2".into(), cx).unwrap();
            })
            .unwrap();
    });
    app.settle().unwrap();
    app.window.shortcut("ctrl-w");
    app.settle().unwrap();
    assert!(app.cx.windows().is_empty());
    app.finish();
}
