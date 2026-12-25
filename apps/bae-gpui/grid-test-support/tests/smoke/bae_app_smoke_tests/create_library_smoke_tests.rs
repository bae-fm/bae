//! The welcome of a computer with no library creates one, which the app opens.

use std::{sync::Arc, time::Duration};

use bae_gpui::RootView;
use bae_gpui_app_host::settings_directory;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    configure_rust_diagnostics, BridgeAppDir, BridgeDiagnosticsConfig, BridgeHost,
    RecordingBugReporter,
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};

use super::{close_window, open_app, report_step, settled_words};

/// Wait until the window draws the control `id`, which a notification of `root` brings.
async fn drawn(
    root: &Entity<RootView>,
    visual: &mut VisualTestContext,
    id: &'static str,
    cx: &mut TestAppContext,
) {
    loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        visual.run_until_parked();
        if visual.debug_bounds(id).is_some() {
            return;
        }
        notified.await;
    }
}

#[gpui::test]
async fn the_welcome_creates_a_library_and_the_app_opens_it(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Start a computer with no library");
    let diagnostics = configure_rust_diagnostics(
        BridgeDiagnosticsConfig::Disabled,
        Arc::new(RecordingBugReporter::default()),
    );
    let directory = BridgeAppDir::temporary().expect("make a temporary app directory");
    let host = BridgeHost::with_test_keyring(diagnostics, directory).expect("build the host");
    let settings = settings_directory();
    let window = open_app(cx, host.clone(), settings.path()).await.expect("open the window");
    let root = window.entity(cx).unwrap();
    let mut visual = VisualTestContext::from_window(window.into(), cx);

    report_step("Create a library from the welcome");
    drawn(&root, &mut visual, "welcome-create", cx).await;
    let click = |visual: &mut VisualTestContext, id| {
        let bounds = visual.debug_bounds(id).expect("the welcome draws the control");
        visual.simulate_click(bounds.center(), Modifiers::none());
    };
    click(&mut visual, "welcome-create");
    visual.run_until_parked();
    visual.simulate_input("Nora");
    click(&mut visual, "welcome-create-confirm");

    report_step("Wait for the new library");
    // The welcome shows until the new library opens.
    loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        if root.read_with(cx, |root, _| root.smoke_first_reads_settled()).is_some() {
            break;
        }
        notified.await;
    }
    // The person's button shows the initials of the typed name, once core's members read gives
    // the person's profile.
    let (sent, received) = async_channel::unbounded();
    let watched = cx.update(|cx| {
        RootView::smoke_watch_person(&root, cx, move || {
            sent.try_send(()).expect("the test waits for the profile");
        })
    });
    assert!(watched, "the new library is open");
    received.recv().await.expect("the members read answers");
    let mut library = HarnessWindow::new(window.into(), cx);
    let words =
        settled_words(&root, &mut library, || "The new library did not open".into(), cx).await;
    assert!(words.iter().any(|word| word == "No albums"), "{words:?}");
    let button = library.visual.debug_bounds("avatar-button").expect("the person's button shows");
    let initials = library.visual.debug_bounds("avatar-initials-N").expect("the initials show");
    assert!(button.contains(&initials.center()), "the person's button draws the initials");
    assert!(visual.debug_bounds("welcome-create-title").is_none());
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0);

    close_window(cx, window).await;
}
