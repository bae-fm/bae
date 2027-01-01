//! What the smoke tests of the whole app share: its window over the real core, and the waits for
//! what a window shows.

mod create_library_smoke_tests;
mod library_smoke_tests;

use std::{
    io::{self, Write},
    path::Path,
    sync::Arc,
};

use async_channel::{Receiver, Sender};
use bae_gpui::{open_window_with_host, BuildStamp, FirstRequest, RootView};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs},
    test_waits::arrived,
    theme::GpuiTheme,
    BridgeHost,
};
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use gpui::{
    Bounds, Pixels, QuitMode, Subscription, TestAppContext, VisualTestContext, WindowAppearance,
    WindowHandle,
};

fn report_step(step: &str) {
    // Write directly to stderr so Bazel sees the step even if it kills the test.
    writeln!(io::stderr(), "Real library smoke test: {step}")
        .expect("write the test step to stderr");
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
    arrived(&cx.executor(), name, drawn).await;
}

/// Sends to `changed` at each change of each `T` that the app makes from now on, while the
/// subscription lasts.
fn watch<T: 'static>(cx: &mut TestAppContext, changed: &Sender<()>) -> Subscription {
    let changed = changed.clone();
    cx.update(|cx| {
        cx.observe_new::<T>(move |_, _, cx| {
            let changed = changed.clone();
            cx.observe_self(move |_, _| {
                changed.try_send(()).expect("the test receives the changes");
            })
            .detach();
        })
    })
}

/// Where `window` paints `words`, if it does.
fn painted(window: &mut HarnessWindow, words: &str) -> Option<Bounds<Pixels>> {
    let mut texts = window.painted_texts().into_iter();
    texts.find_map(|(said, bounds)| (said == words).then_some(bounds))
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
                time_zone: std::rc::Rc::new(bae_gpui_bae_kit_services::read_device_zone),
                network_names: std::rc::Rc::new(|_, _| gpui::Task::ready(Default::default())),
                open_windows_security: std::rc::Rc::new(|_, _| {
                    panic!("this test opens no Windows Security")
                }),
                open_folder: std::rc::Rc::new(|_, _, _| {
                    panic!("no test of a real library opens a folder")
                }),
                pick_path: std::rc::Rc::new(|_, _| {
                    panic!("no test of a real library opens a file picker")
                }),
            },
            BuildStamp { version: "0.0-dev", revision: None },
            FirstRequest::Discover,
            None,
            Default::default(),
        )
    });
    arrived(&cx.executor(), "the app's window", opening).await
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
    let closed = arrived(&cx.executor(), "the window's close", received.recv()).await;
    closed.expect("the real window closed");
}
