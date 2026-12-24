use std::{
    io::{self, Write},
    path::Path,
    sync::Arc,
    time::Duration,
};

use bae_gpui::{open_window_with_host, BuildStamp, FirstRequest, RootView};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    configure_rust_diagnostics,
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
    BridgeAppDir, BridgeDiagnosticsConfig, BridgeHost, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::PlaybackStore;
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
                open_folder: std::rc::Rc::new(|_, _, _| {
                    panic!("no test of a real library opens a folder")
                }),
            },
            BuildStamp { version: "0.0-dev", revision: None },
            FirstRequest::Discover,
            None,
            Default::default(),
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

/// The words the window paints once a library has opened and its first reads have settled.
/// `log` says what the app did, for a failure.
async fn settled_words(
    root: &Entity<RootView>,
    window: &mut HarnessWindow,
    log: impl Fn() -> String,
    cx: &mut TestAppContext,
) -> Vec<String> {
    let settled = loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        let opened = root
            .read_with(cx, |root, _| root.smoke_library_settled())
            .unwrap_or_else(|error| panic!("{error}\n{}", log()));
        if let Some(settled) = opened {
            break settled;
        }
        notified.await;
    };
    settled.await;
    window.visual.run_until_parked();
    // A view drawn again from its cache records no words.
    window.visual.update(|window, _| window.refresh());
    window.visual.run_until_parked();
    window.painted_words()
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
    // The welcome shows until the new library opens.
    loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        if root.read_with(cx, |root, _| root.smoke_work_counts()).is_some() {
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
    settled_words(&root, &mut library, || "The new library did not open".into(), cx).await;
    let button = library.visual.debug_bounds("avatar-button").expect("the person's button shows");
    let initials = library.visual.debug_bounds("avatar-initials-N").expect("the initials show");
    assert!(button.contains(&initials.center()), "the person's button draws the initials");
    assert!(visual.debug_bounds("welcome-create-title").is_none());
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0);

    close_window(cx, window).await;
}

#[gpui::test]
async fn real_library_settles_with_its_first_reads(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Prepare the fixture");
    let fixture = RealLibraryFixture::empty().await.expect("prepare the real library");
    report_step("Open the window");
    let settings = crate::settings_directory();
    let window = open_app(cx, fixture.host.clone(), settings.path())
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));

    report_step("Watch for the empty library");
    let root = window.entity(cx).unwrap();
    let mut library = HarnessWindow::new(window.into(), cx);
    let words = settled_words(&root, &mut library, || fixture.log_tail(), cx).await;
    assert!(words.iter().any(|word| word == "No albums"), "{words:?}\n{}", fixture.log_tail());
    let (core_work, undelivered) =
        root.read_with(cx, |root, _| root.smoke_work_counts()).unwrap_or_else(|| {
            panic!("The fixture closed before the library check\n{}", fixture.log_tail())
        });
    eprintln!("The library appeared with {core_work} core work and {undelivered} undelivered live query changes.");
    report_step("Wait for the first reads");
    root.read_with(cx, |root, _| root.smoke_first_reads_settled())
        .unwrap_or_else(|| {
            panic!("The fixture closed before its first reads settled\n{}", fixture.log_tail())
        })
        .await;
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0, "{}", fixture.log_tail());

    close_window(cx, window).await;
}

#[gpui::test]
async fn play_starts_the_playing_track(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Prepare the fixture");
    let fixture = RealLibraryFixture::six_albums().await.expect("prepare the real library");
    // What plays arrives from core's playback thread, and changes an entity of the playback
    // store alone, so the test waits on that entity.
    let (changed, playback_changes) = async_channel::unbounded();
    let _playback = cx.update(|cx| {
        cx.observe_new::<PlaybackStore>(move |store, _, cx| {
            let changed = changed.clone();
            cx.observe(store.now_playing(), move |_, _, _| {
                changed.try_send(()).expect("the test receives playback's changes");
            })
            .detach();
            cx.observe(store.failure(), |_, failure, cx| {
                if let Some(failure) = failure.read(cx) {
                    panic!("playback failed: {failure:?}");
                }
            })
            .detach();
        })
    });
    report_step("Open the window");
    let settings = crate::settings_directory();
    let window = open_app(cx, fixture.host.clone(), settings.path())
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));
    let root = window.entity(cx).unwrap();
    let mut library = HarnessWindow::new(window.into(), cx);
    let words = settled_words(&root, &mut library, || fixture.log_tail(), cx).await;
    let card = library
        .painted_texts()
        .into_iter()
        .find(|(said, _)| said == "Album 05")
        .unwrap_or_else(|| panic!("{words:?}\n{}", fixture.log_tail()));

    report_step("Play the album from its page");
    library.visual.simulate_click(card.1.center(), Modifiers::none());
    library.visual.run_until_parked();
    let page_read = root
        .read_with(cx, |root, _| root.smoke_first_reads_settled())
        .expect("the library is open");
    page_read.await;
    library.visual.run_until_parked();
    library.click("album-header-play");
    report_step("Wait for the playing track in the bar");
    loop {
        library.visual.run_until_parked();
        // A view drawn again from its cache records no words.
        library.visual.update(|window, _| window.refresh());
        library.visual.run_until_parked();
        let painted: Vec<_> =
            library.painted_elements().into_iter().map(|(_, said, _)| said).collect();
        if painted.iter().any(|said| said == "Now playing, Track 1 by Artist") {
            break;
        }
        playback_changes.recv().await.expect("the playback store is open");
    }

    close_window(cx, window).await;
}
