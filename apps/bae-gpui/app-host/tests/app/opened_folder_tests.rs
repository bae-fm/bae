//! What the app does with a folder that a launch names while it has no open library.
//!
//! No work budgets: the launch arrives from another process, and no input draws.

use bae_gpui::instance::OpenRequest;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeOpenError};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use gpui::{AppContext, Keystroke, TestAppContext};

use crate::FakeApp;

/// A folder of the computer, and the launch that names it.
struct LaunchFolder {
    parent: tempfile::TempDir,
}

impl LaunchFolder {
    #[expect(clippy::disallowed_methods, reason = "a launch names a folder of the computer")]
    fn new() -> Self {
        let parent = tempfile::tempdir().expect("create a folder to launch from");
        std::fs::create_dir(parent.path().join("Album")).expect("create a folder to import");
        Self { parent }
    }

    fn open(&self, app: &mut FakeApp) {
        app.receive_open(OpenRequest::from_launch(self.parent.path().into(), ["Album".into()]));
    }

    /// What core is given to watch this folder.
    fn watched(&self) -> String {
        format!("{:?}", self.parent.path().join("Album").into_os_string().into_encoded_bytes())
    }
}

fn busy() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "database busy")
}

/// The app as it launches, while its library's open has no answer yet.
async fn opening_app(library: FakeLibrary) -> FakeApp {
    let host = FakeBridgeHost::with_library(library);
    host.line.hold("open_library");
    let app = FakeApp::open(host).await;
    // Hands on each answer but the open's.
    app.cx.run_until_parked();
    while app.host.line.hand_on_next() {
        app.cx.run_until_parked();
    }
    assert_eq!(app.host.line.call_count("open_library"), 1, "the library is opening");
    app
}

const NO_LIBRARY: [&str; 2] = ["No library open", "Open a library, then add the folder again."];

/// Expects one window beside the app's, which says `said`, that a library is to be opened first,
/// and that core was given no folder. Then closes that notice.
fn assert_no_library_reported(app: &mut FakeApp, said: [&str; 2]) {
    let main = app.root.window_id();
    let mut beside = app.cx.windows();
    beside.retain(|window| window.window_id() != main);
    assert_eq!(beside.len(), 1, "one notice opens");
    let mut notice = HarnessWindow::new(beside[0], &app.cx);
    let words = notice.painted_words();
    // A notice keeps its last two words on one line, with a no-break space between them.
    let words: Vec<_> = words.iter().map(|said| said.replace('\u{a0}', " ")).collect();
    for expected in said {
        assert!(words.iter().any(|word| word == expected), "{expected}: {words:?}");
    }
    assert!(app.host.line.arguments("add_watched_folder").is_empty());
    notice.click("launch-close");
    assert_eq!(app.cx.windows().len(), 1, "Close closes the notice");
}

/// Chooses Close library, and leaves the close to run.
fn start_closing_the_library(app: &mut FakeApp) {
    let chosen = app.cx.update_window(app.root.into(), |_, window, cx| {
        window.dispatch_keystroke(Keystroke::parse("ctrl-shift-w").expect("a keystroke"), cx)
    });
    assert!(chosen.expect("the test window is open"), "the window takes the shortcut");
    assert!(app.host.line.arguments("close_library").is_empty(), "the close has yet to end");
}

#[gpui::test]
async fn folder_waits_for_the_opening_library(_cx: &mut TestAppContext) {
    let mut app = opening_app(FakeLibrary::new("library-1")).await;
    let folder = LaunchFolder::new();
    folder.open(&mut app);
    app.cx.run_until_parked();
    assert!(app.host.line.arguments("add_watched_folder").is_empty());
    assert_eq!(app.cx.windows().len(), 1);

    app.host.line.release("open_library");
    app.settle().unwrap();

    app.assert_library_shows();
    assert_eq!(app.host.line.arguments("add_watched_folder"), [folder.watched()]);
    assert_eq!(app.cx.windows().len(), 1, "no notice opens");
    app.finish();
}

#[gpui::test]
async fn folder_of_a_failed_opening_is_reported(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("busy-library");
    library.open = Err(BridgeOpenError::Failed { error: busy() });
    let mut app = opening_app(library).await;
    LaunchFolder::new().open(&mut app);

    app.host.line.release("open_library");
    app.settle().unwrap();

    assert_no_library_reported(&mut app, NO_LIBRARY);
    app.finish();
}

#[gpui::test]
async fn folder_on_the_welcome_is_reported_in_the_apps_language(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open_in(FakeBridgeHost::empty_device(), "pl").await;
    app.settle().unwrap();

    LaunchFolder::new().open(&mut app);
    app.settle().unwrap();

    let said =
        ["Nie otwarto żadnej biblioteki", "Otwórz bibliotekę, a potem dodaj folder ponownie."];
    assert_no_library_reported(&mut app, said);
    app.finish();
}

#[gpui::test]
async fn folder_on_the_welcome_is_reported(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();

    LaunchFolder::new().open(&mut app);
    app.settle().unwrap();

    assert_no_library_reported(&mut app, NO_LIBRARY);
    app.finish();
}

#[gpui::test]
async fn folder_of_a_closing_library_is_reported(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();

    start_closing_the_library(&mut app);
    LaunchFolder::new().open(&mut app);
    app.settle().unwrap();

    assert_eq!(app.host.line.call_count("close_library"), 1);
    assert_no_library_reported(&mut app, NO_LIBRARY);
    app.finish();
}

#[gpui::test]
async fn folder_of_a_failed_close_is_reported(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("unclosable");
    library.close = Err(busy());
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();

    start_closing_the_library(&mut app);
    LaunchFolder::new().open(&mut app);
    app.settle().unwrap();

    assert_no_library_reported(&mut app, NO_LIBRARY);
    assert_eq!(app.shown_error_detail().as_deref(), Some("database busy"));
    app.finish();
}
