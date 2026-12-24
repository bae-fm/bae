use std::{
    io::{self, Write},
    path::Path,
    sync::Arc,
    time::Duration,
};

use bae_gpui::{open_window_with_host, BuildStamp, FirstRequest, RootView};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    configure_rust_diagnostics,
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
    BridgeAppDir, BridgeDiagnosticsConfig, BridgeHost, RecordingBugReporter,
};
use bae_gpui_fixtures::RealLibraryFixture;
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use gpui::{
    Entity, Modifiers, QuitMode, TestAppContext, VisualTestContext, WindowAppearance, WindowHandle,
};

fn report_step(step: &str) {
    // Write directly to stderr so Bazel sees the step even if it kills the test.
    writeln!(io::stderr(), "Real library smoke test: {step}")
        .expect("write the test step to stderr");
}

/// The app's window over the real core `host`.
async fn open_app(
    cx: &mut TestAppContext,
    host: Arc<BridgeHost>,
    settings: &Path,
) -> gpui::Result<WindowHandle<RootView>> {
    cx.update(|cx| {
        cx.set_quit_mode(QuitMode::Explicit);
        cx.set_reduce_motion(true);
        cx.set_global(GpuiAppearancePreferences::open(settings));
        open_window_with_host(
            cx,
            GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
            || Ok(LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }),
            MessageBugs::new(|detail| panic!("{detail}")),
            host,
            BrowseSortPreferences::new(settings),
            GpuiRestorePreference::open(settings),
            std::rc::Rc::new(|_| {}),
            ThisComputer {
                name: "Test computer".into(),
                scanner_camera: std::rc::Rc::new(|| {
                    panic!("no test of a real library scans a code")
                }),
                now: std::rc::Rc::new(std::time::SystemTime::now),
                network_names: std::rc::Rc::new(|_, _| gpui::Task::ready(Default::default())),
            },
            BuildStamp { version: "0.0-dev", revision: None },
            FirstRequest::Discover,
        )
    })
    .await
}

async fn close_window(cx: &mut TestAppContext, window: WindowHandle<RootView>) {
    report_step("Close the window");
    let (sent, received) = async_channel::bounded(1);
    let _closed = cx.update(|cx| {
        cx.on_window_closed(move |_, id| {
            if id == window.window_id() {
                sent.try_send(()).expect("the test receives the window close signal");
            }
        })
    });
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_keystrokes("ctrl-w");
    received.recv().await.expect("the real window closed");
}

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

/// The first line the open library's profile shows that names a person. `log` says what the app
/// did, for a failure.
async fn profile_line(
    root: &Entity<RootView>,
    log: impl Fn() -> String,
    cx: &mut TestAppContext,
) -> String {
    let profile_ready = loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        let (sent, received) = async_channel::bounded(1);
        let mut sent = Some(sent);
        let watching = cx
            .update(|cx| {
                RootView::smoke_watch_profile(root, cx, move |line, _| {
                    if let Some(sent) = sent.take_if(|_| line != "No name") {
                        sent.try_send(line).expect("The test receives the profile line");
                    }
                })
            })
            .unwrap_or_else(|error| panic!("{error}\n{}", log()));
        if watching {
            break received;
        }
        notified.await;
    };
    profile_ready
        .recv()
        .await
        .unwrap_or_else(|error| panic!("The profile watch ended: {error}\n{}", log()))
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
    let settings = crate::settings_directory();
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
    loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        if root.read_with(cx, |root, _| root.smoke_work_counts()).is_some() {
            break;
        }
        notified.await;
    }
    assert_eq!(profile_line(&root, || "The new library did not open".into(), cx).await, "Nora");
    root.read_with(cx, |root, _| root.smoke_first_reads_settled())
        .expect("the new library is open")
        .await;
    visual.run_until_parked();
    assert!(visual.debug_bounds("welcome-create-title").is_none());
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0);

    close_window(cx, window).await;
}

#[gpui::test]
async fn real_library_settles_with_its_first_profile(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Prepare the fixture");
    let fixture = RealLibraryFixture::empty().await.expect("prepare the real library");
    report_step("Open the window");
    let settings = crate::settings_directory();
    let window = open_app(cx, fixture.host.clone(), settings.path())
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));

    report_step("Watch for the first profile");
    let root = window.entity(cx).unwrap();
    let line = profile_line(&root, || fixture.log_tail(), cx).await;
    let (core_work, undelivered) =
        root.read_with(cx, |root, _| root.smoke_work_counts()).unwrap_or_else(|| {
            panic!("The fixture closed before the profile check\n{}", fixture.log_tail())
        });
    assert_eq!(
        line,
        RealLibraryFixture::PROFILE,
        "Core work: {core_work}, undelivered live query changes: {undelivered}\n{}",
        fixture.log_tail()
    );
    eprintln!("The profile appeared with {core_work} core work and {undelivered} undelivered live query changes.");
    report_step("Wait for the first reads");
    root.read_with(cx, |root, _| root.smoke_first_reads_settled())
        .unwrap_or_else(|| {
            panic!("The fixture closed before its first reads settled\n{}", fixture.log_tail())
        })
        .await;
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0, "{}", fixture.log_tail());

    close_window(cx, window).await;
}
