//! What the smoke tests of the whole app share: its window over the real core, and the words it
//! paints once the library has opened.

mod create_library_smoke_tests;
mod library_smoke_tests;

use std::{
    future::Future,
    io::{self, Write},
    path::Path,
    sync::Arc,
    time::Duration,
};

use async_channel::Receiver;
use bae_gpui::{open_window_with_host, BuildStamp, FirstRequest, RootView};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
    BridgeHost,
};
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use gpui::{
    Entity, FutureExt, QuitMode, TestAppContext, VisualTestContext, WindowAppearance, WindowHandle,
};

/// How long one wait of a smoke test lasts before the test fails. bae's GPUI patch removes the
/// executor's own limit on a parked test, so without this one a wait that never ends lasts until
/// the test target's limit, which names no event.
const WAIT_LIMIT: Duration = Duration::from_secs(30);

fn report_step(step: &str) {
    // Write directly to stderr so Bazel sees the step even if it kills the test.
    writeln!(io::stderr(), "Real library smoke test: {step}")
        .expect("write the test step to stderr");
}

/// Awaits `event`, and fails the test naming it as `name` when it has not come within
/// [`WAIT_LIMIT`].
async fn arrived<F: Future>(cx: &TestAppContext, name: &str, event: F) -> F::Output {
    // The dispatcher's clock advances with real time while a test parks, so a timer on it ends a
    // wait that nothing else wakes.
    let limited = event.with_timeout(WAIT_LIMIT, &cx.executor());
    let Ok(output) = limited.await else { panic!("{name} did not come within {WAIT_LIMIT:?}") };
    output
}

/// Waits until `shows` finds what `name` names in `window`, which draws it after one of `changes`:
/// the changes of the entity whose value brings it, sent from before the window opened.
async fn shown(
    cx: &TestAppContext,
    name: &str,
    window: &mut HarnessWindow,
    changes: &Receiver<()>,
    mut shows: impl FnMut(&mut HarnessWindow) -> bool,
) {
    let drawn = async {
        loop {
            window.visual.run_until_parked();
            if shows(window) {
                return;
            }
            changes.recv().await.expect("the test observes the entity");
        }
    };
    arrived(cx, name, drawn).await;
}

/// The app's window over the real core `host`.
async fn open_app(
    cx: &mut TestAppContext,
    host: Arc<BridgeHost>,
    settings: &Path,
) -> gpui::Result<WindowHandle<RootView>> {
    let opening = cx.update(|cx| {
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
    });
    arrived(cx, "the app's window", opening).await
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
    let closed = arrived(cx, "the window's close", received.recv()).await;
    closed.expect("the real window closed");
}

/// The words the window paints once a library has opened and its first reads have settled.
/// `log` says what the app did, for a failure.
async fn settled_words(
    root: &Entity<RootView>,
    window: &mut HarnessWindow,
    log: impl Fn() -> String,
    cx: &mut TestAppContext,
) -> Vec<String> {
    let reads_settled = async {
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
    };
    arrived(cx, "the open library's first reads", reads_settled).await;
    window.visual.run_until_parked();
    // A view drawn again from its cache records no words.
    window.visual.update(|window, _| window.refresh());
    window.visual.run_until_parked();
    window.painted_words()
}
