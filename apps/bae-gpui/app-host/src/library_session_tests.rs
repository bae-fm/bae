use std::sync::Arc;

use bae_gpui::{open_window_with_host, RootView};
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
async fn library_session_discloses_copies_and_retries_discovery(cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::empty_device();
    host.discovery = Err(BridgeError::diagnostic(
        BridgeErrorCategory::Network,
        "The fixture refused the request",
    ));
    let host = Arc::new(host);
    let (mut visual, _) = fake_window(host.clone(), cx).await;
    settle_fake(&host, &mut visual);

    click(&mut visual, "library-details");
    assert!(visual.debug_bounds("alert-causes").is_some());
    click(&mut visual, "alert-copy");
    assert_eq!(
        visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("The fixture refused the request")
    );
    click(&mut visual, "dismiss-library-details");
    assert!(visual.debug_bounds("alert-causes").is_none());

    click(&mut visual, "retry-library");
    settle_fake(&host, &mut visual);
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
    let (mut visual, _) = fake_window(host.clone(), cx).await;
    settle_fake(&host, &mut visual);
    assert!(visual.debug_bounds("library-details").is_none());
    click(&mut visual, "retry-library");
    settle_fake(&host, &mut visual);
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
        root.switch_library("library-2".into(), cx);
    });
    settle_fake(&host, &mut visual);
    visual.simulate_keystrokes("ctrl-w");
    settle_fake(&host, &mut visual);
    assert!(cx.windows().is_empty());
}
