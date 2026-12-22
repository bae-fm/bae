use std::sync::Arc;

use bae_gpui::{open_window_with_host, test_support::assert_render_budget, RootView};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
    BridgeError, BridgeErrorCategory, BridgeOpenError,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_services::file_panels::FilePanel;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, WindowAppearance};

async fn fake_window(
    host: Arc<FakeBridgeHost>,
    cx: &mut TestAppContext,
) -> (VisualTestContext, Entity<RootView<FakeBridgeHost>>) {
    let window = cx
        .update(|cx| {
            cx.set_reduce_motion(true);
            let theme = GpuiTheme::resolve(GpuiAppearance::default(), WindowAppearance::Light);
            open_window_with_host(
                cx,
                theme,
                || Ok(LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }),
                MessageBugs::new(|detail| panic!("{detail}")),
                host,
            )
        })
        .await
        .unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    (visual, root)
}

fn settle_fake(host: &FakeBridgeHost, visual: &mut VisualTestContext) {
    visual.run_until_parked();
    while host.line.hand_on_next() {
        visual.run_until_parked();
    }
    host.line.check_for_failure().unwrap();
}

fn click(visual: &mut VisualTestContext, selector: &'static str) {
    let bounds =
        visual.debug_bounds(selector).unwrap_or_else(|| panic!("Missing button {selector}"));
    visual.simulate_click(bounds.center(), Modifiers::none());
}

#[gpui::test]
async fn library_session_shows_a_failed_close_after_a_cancelled_seed(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("failed-seed");
    library.seed = Err(BridgeError::Cancelled);
    library.close =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture could not close"));
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let (mut visual, _) = fake_window(host.clone(), cx).await;
    settle_fake(&host, &mut visual);
    assert!(visual.debug_bounds("library-details").is_some());
}

async fn discovery_failure_window(
    cx: &mut TestAppContext,
) -> (Arc<FakeBridgeHost>, VisualTestContext, Entity<RootView<FakeBridgeHost>>) {
    let mut host = FakeBridgeHost::empty_device();
    host.discovery = Err(BridgeError::diagnostic(
        BridgeErrorCategory::Network,
        "The fixture refused the request",
    ));
    let host = Arc::new(host);
    let (mut visual, root) = fake_window(host.clone(), cx).await;
    settle_fake(&host, &mut visual);
    (host, visual, root)
}

#[gpui::test]
async fn library_session_opens_discovery_details(cx: &mut TestAppContext) {
    let (_, mut visual, root) = discovery_failure_window(cx).await;
    let details = visual.debug_bounds("library-details").expect("the notice offers Details");
    let retry = visual.debug_bounds("retry-library").expect("the notice offers Retry");
    assert!(visual.debug_bounds("alert-causes").is_none());
    // Opening the alert also transfers focus from Details to OK.
    assert_render_budget(cx, &root, 3, || click(&mut visual, "library-details"));
    assert!(visual.debug_bounds("alert-causes").is_some());
    assert_eq!(visual.debug_bounds("library-details"), Some(details));
    assert_eq!(visual.debug_bounds("retry-library"), Some(retry));
}

#[gpui::test]
async fn library_session_copies_discovery_details(cx: &mut TestAppContext) {
    let (_, mut visual, root) = discovery_failure_window(cx).await;
    click(&mut visual, "library-details");
    assert_render_budget(cx, &root, 2, || click(&mut visual, "alert-copy"));
    assert!(visual.debug_bounds("alert-causes").is_some());
    assert_eq!(
        visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("The fixture refused the request")
    );
}

#[gpui::test]
async fn library_session_dismisses_discovery_details(cx: &mut TestAppContext) {
    let (_, mut visual, root) = discovery_failure_window(cx).await;
    click(&mut visual, "library-details");
    assert!(visual.debug_bounds("alert-causes").is_some());
    assert_render_budget(cx, &root, 2, || click(&mut visual, "dismiss-library-details"));
    assert!(visual.debug_bounds("alert-causes").is_none());
    assert!(visual.debug_bounds("library-details").is_some());
    assert!(visual.debug_bounds("retry-library").is_some());
}

#[gpui::test]
async fn library_session_retries_discovery(cx: &mut TestAppContext) {
    let (host, mut visual, root) = discovery_failure_window(cx).await;
    assert_render_budget(cx, &root, 3, || {
        click(&mut visual, "retry-library");
        settle_fake(&host, &mut visual);
    });
    assert!(visual.debug_bounds("library-details").is_some());
    assert!(visual.debug_bounds("retry-library").is_some());
    let calls = host.line.calls();
    let names: Vec<_> = calls.iter().map(|call| call.name.as_str()).collect();
    assert_eq!(
        names,
        ["unfinished_removal", "list_libraries", "unfinished_removal", "list_libraries"]
    );
}

#[gpui::test]
async fn library_session_retries_a_locked_open_by_id(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("locked-library");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The fixture is locked"),
    });
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let (mut visual, root) = fake_window(host.clone(), cx).await;
    settle_fake(&host, &mut visual);
    assert!(visual.debug_bounds("library-locked-title").is_some());
    assert_render_budget(cx, &root, 4, || {
        click(&mut visual, "retry-library");
        settle_fake(&host, &mut visual);
    });
    assert!(visual.debug_bounds("library-locked-title").is_some());
    assert!(visual.debug_bounds("retry-library").is_some());
    assert!(visual.debug_bounds("library-details").is_none());
    let calls = host.line.calls();
    let opens: Vec<_> = calls.iter().filter(|call| call.name == "open_library").collect();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[0], opens[1]);
}

#[gpui::test]
async fn library_session_drops_a_picker_request_when_switching(cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    let host = Arc::new(host);
    let (mut visual, root) = fake_window(host.clone(), cx).await;
    settle_fake(&host, &mut visual);
    root.update(cx, |root, cx| {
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
    });
    settle_fake(&host, &mut visual);
    visual.simulate_keystrokes("ctrl-w");
    settle_fake(&host, &mut visual);
    assert!(cx.windows().is_empty());
}
