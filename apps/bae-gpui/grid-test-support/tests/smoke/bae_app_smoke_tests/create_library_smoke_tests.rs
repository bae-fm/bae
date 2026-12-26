//! The welcome of a computer with no library creates one, which the app opens.

use std::{sync::Arc, time::Duration};

use bae_gpui::RootView;
use bae_gpui_app_host::settings_directory;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    configure_rust_diagnostics, test_waits::arrived, BridgeAppDir, BridgeDiagnosticsConfig,
    BridgeHost, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::WelcomeListings;
use gpui::TestAppContext;

use super::{close_window, open_app, report_step, settled_words, shown};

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
    // The welcome offers its choices once core has listed the libraries, and the list's answer
    // changes the list's entity and the welcome, not the root view.
    let (changed, listing_changes) = async_channel::unbounded();
    let _listings = cx.update(|cx| {
        cx.observe_new::<WelcomeListings>(move |_, _, cx| {
            let changed = changed.clone();
            cx.observe_self(move |_, _| {
                changed.try_send(()).expect("the test receives the list's changes");
            })
            .detach();
        })
    });
    let window = open_app(cx, host.clone(), settings.path()).await.expect("open the window");
    let root = window.entity(cx).unwrap();
    let mut library = HarnessWindow::new(window.into(), cx);

    report_step("Create a library from the welcome");
    shown(cx, "the welcome's Create button", &mut library, &listing_changes, |window| {
        window.visual.debug_bounds("welcome-create").is_some()
    })
    .await;
    library.click("welcome-create");
    library.visual.run_until_parked();
    library.type_text("Nora");
    library.click("welcome-create-confirm");

    report_step("Wait for the new library");
    // The welcome shows until the new library opens.
    let opened = async {
        loop {
            let notified = root.next_notification(Duration::ZERO, cx);
            if root.read_with(cx, |root, _| root.smoke_first_reads_settled()).is_some() {
                return;
            }
            notified.await;
        }
    };
    arrived(&cx.executor(), "the new library", opened).await;
    // The person's button shows the initials of the typed name, once core's members read gives
    // the person's profile.
    let (sent, received) = async_channel::unbounded();
    let watched = cx.update(|cx| {
        RootView::smoke_watch_person(&root, cx, move || {
            sent.try_send(()).expect("the test waits for the profile");
        })
    });
    assert!(watched, "the new library is open");
    let profile = arrived(&cx.executor(), "the person's profile", received.recv()).await;
    profile.expect("the members read answers");
    let words =
        settled_words(&root, &mut library, || "The new library did not open".into(), cx).await;
    assert!(words.iter().any(|word| word == "No albums"), "{words:?}");
    let button = library.visual.debug_bounds("avatar-button").expect("the person's button shows");
    let initials = library.visual.debug_bounds("avatar-initials-N").expect("the initials show");
    assert!(button.contains(&initials.center()), "the person's button draws the initials");
    assert!(library.visual.debug_bounds("welcome-create-title").is_none());
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0);

    close_window(cx, window).await;
}
