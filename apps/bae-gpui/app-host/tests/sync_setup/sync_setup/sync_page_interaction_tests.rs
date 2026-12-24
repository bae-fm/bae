//! The Sync page that *Sync* opens in the Settings window's Library pane.

use std::{sync::Arc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::BridgeAccessKeyOutcome;
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, RecordedCall};
use bae_gpui_fixtures::settings::sync_page as fixture;
use bae_gpui_work_budgets::{self as budgets, WorkBudget};
use gpui::TestAppContext;

use crate::{settings_directory, FakeApp};

/// The calls of core that the page makes.
const PAGE_CALLS: [&str; 3] = ["generate_restore_code", "retry_now", "use_access_key"];

/// The restore code that the fake core answers with.
const RESTORE_CODE: &str = "SETU-PCOD-E001";

const REPLACE_KEY: &str = "sync-cloud-home-replace-key";

/// The Settings window on its Library pane.
struct Page {
    app: FakeApp,
    window: HarnessWindow,
    _preferences: tempfile::TempDir,
}

impl Page {
    /// The Library pane over `host`'s library.
    async fn library(host: FakeBridgeHost) -> Self {
        let mut app = FakeApp::open(host).await;
        app.settle().expect("the library opens");
        let preferences = settings_directory();
        let mut window = app.open_settings(preferences.path()).await;
        window.click("settings-pane-1");
        app.settle().expect("the Library pane opens");
        Self { app, window, _preferences: preferences }
    }

    /// [`Self::library`] with the Sync page open and its restore code read.
    async fn open(host: FakeBridgeHost) -> Self {
        let mut page = Self::library(host).await;
        page.click("library-sync");
        page
    }

    fn click(&mut self, id: &'static str) {
        self.window.click(id);
        self.app.settle().expect("the click settles");
    }

    fn type_in(&mut self, id: &'static str, text: &str) {
        self.click(id);
        self.window.type_text(text);
        self.app.settle().expect("the field takes the text");
    }

    /// Clicks `id` and holds the window's work to `budget`. The calls of core that the click
    /// made of [`PAGE_CALLS`].
    fn press(&mut self, budget: WorkBudget, id: &'static str) -> Vec<RecordedCall> {
        let before = self.app.host.line.calls().len();
        let window = &mut self.window;
        self.app.counted(budget, |_| window.click(id));
        self.calls_since(before)
    }

    /// Hands on the answer of the held call `name`, and holds the window's work to `budget`.
    fn answer(&mut self, budget: WorkBudget, name: &str) {
        self.app.counted(budget, |app| app.host.line.release(name));
    }

    fn calls_since(&self, before: usize) -> Vec<RecordedCall> {
        let mut calls = self.app.host.line.calls().split_off(before);
        calls.retain(|call| PAGE_CALLS.contains(&call.name.as_str()));
        calls
    }

    fn click_main(&mut self, id: &'static str) {
        self.app.window.click(id);
        self.app.settle().expect("the click settles");
    }

    /// Whether the main window paints `words`.
    fn main_says(&mut self, words: &str) -> bool {
        self.app.window.painted_words().iter().any(|painted| painted == words)
    }

    fn says(&mut self, words: &str) -> bool {
        self.window.painted_words().iter().any(|painted| painted == words)
    }

    fn shows(&mut self, id: &'static str) -> bool {
        self.window.visual.debug_bounds(id).is_some()
    }

    /// The role and name of each control of the sheet, in order. The window's accessibility tree
    /// is active.
    fn sheet_controls(&mut self) -> Vec<(String, String)> {
        let tree = self.window.read_in_order();
        let dialog = tree
            .iter()
            .position(|node| node["aria"]["role"] == "Dialog")
            .expect("the sheet is a dialog");
        let controls = tree[dialog..].iter().filter_map(|node| {
            let role = node["aria"]["role"].as_str()?;
            matches!(role, "TextInput" | "PasswordInput" | "Button" | "DefaultButton").then(|| {
                let name = node["aria"]["label"].as_str().unwrap_or_default();
                (role.to_owned(), name.to_owned())
            })
        });
        controls.collect()
    }

    /// The name of each button of the window, in order. The window's accessibility tree is
    /// active.
    fn page_buttons(&mut self) -> Vec<String> {
        let tree = self.window.read_in_order();
        let buttons = tree.iter().filter(|node| {
            matches!(node["aria"]["role"].as_str(), Some("Button" | "DefaultButton"))
        });
        buttons.map(|node| node["aria"]["label"].as_str().unwrap_or_default().to_owned()).collect()
    }

    fn finish(mut self) {
        self.app.close_windows_beside_the_main_one();
        self.app.finish();
    }
}

#[gpui::test]
async fn replace_key_opens_the_key_sheet(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;

    let calls = page.press(budgets::person_press("replace_key_opens_the_key_sheet"), REPLACE_KEY);

    assert_eq!(calls, []);
    assert!(page.shows("sheet"));
    assert!(page.says("S3 key"));
    page.click("s3-key-save");
    assert!(page.shows("sheet"), "Save waits for both fields");
    page.finish();

    let mut page = Page::open(fixture::s3()).await;
    page.click(REPLACE_KEY);
    page.window.activate_accessibility();
    let names: Vec<String> = page.sheet_controls().into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, ["Access key ID", "Secret access key", "Cancel", "Save"]);
    assert_eq!(page.window.focused_aria()["label"], "Access key ID");
    page.finish();
}

#[gpui::test]
async fn sync_opens_the_page(_cx: &mut TestAppContext) {
    let mut page = Page::library(fixture::s3()).await;
    page.app.host.line.hold("generate_restore_code");

    let calls = page.press(budgets::person_press("sync_opens_the_page"), "library-sync");
    page.answer(budgets::sync_page_restore_code(), "generate_restore_code");

    assert_eq!(calls, [RecordedCall::new("generate_restore_code", "")]);
    assert!(page.says("Synced"));
    assert!(page.says("Show"), "the code is shown in part");
    assert!(!page.says(RESTORE_CODE));
    page.finish();

    let mut page = Page::open(fixture::s3()).await;
    page.window.activate_accessibility();
    let caption = ["Minimize", "Maximize", "Close"];
    let controls = ["Back to Library", "Replace key…", "Show", "Print…", "Copy"];
    assert_eq!(page.page_buttons(), [&caption[..], &controls[..]].concat());
    assert_eq!(page.window.focused_aria()["label"], "Back to Library");
    page.finish();
}

#[gpui::test]
async fn show_shows_the_restore_code(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;

    let calls =
        page.press(budgets::person_press("show_shows_the_restore_code"), "restore-code-show");

    assert_eq!(calls, []);
    assert!(page.says(RESTORE_CODE));
    page.finish();
}

#[gpui::test]
async fn retry_now_asks_core_to_sync(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::offline()).await;

    let calls = page.press(budgets::person_press("retry_now_asks_core_to_sync"), "sync-fix");

    assert_eq!(calls, [RecordedCall::new("retry_now", "")]);
    assert!(page.says("Offline"));
    page.finish();
}

#[gpui::test]
async fn library_goes_back(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;

    let calls = page.press(budgets::person_press("library_goes_back"), "settings-back");

    assert_eq!(calls, []);
    assert!(page.says("Library folder"));
    page.finish();
}

#[gpui::test]
async fn reset_from_cloud_closes_the_library_before_it_resets(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::replaced()).await;
    page.click("sync-fix");
    assert!(page.main_says("Another copy of bae replaced this computer in the library."));
    let library = page.app.host.prepared(Arc::new(FakeLibrary::new("library-1")));
    let library = Arc::new(library);
    page.app.host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    page.click_main("reset-from-cloud");
    let before = page.app.host.line.calls().len();

    page.click_main("alert-answer-0");

    let calls = page.app.host.line.calls().split_off(before);
    let order: Vec<_> = calls
        .iter()
        .map(|call| call.name.as_str())
        .filter(|name| ["close_library", "confirm_reset"].contains(name))
        .collect();
    assert_eq!(order, ["close_library", "confirm_reset"]);
    page.finish();
}

#[gpui::test]
async fn back_from_the_restore_screen_opens_the_library_again(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::new_restore_code()).await;
    page.click("sync-fix");
    assert!(page.main_says("Restore this library"));
    let before = page.app.host.line.calls().len();

    page.click_main("welcome-code-cancel");

    let calls = page.app.host.line.calls().split_off(before);
    assert!(calls.iter().any(|call| call.name == "open_library"), "{calls:?}");
    assert!(!page.main_says("Restore this library"));
    page.finish();
}

#[gpui::test]
async fn a_refused_key_keeps_its_fields(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;
    page.app.host.opened_settings().sync().replies.lock().unwrap().access_key =
        BridgeAccessKeyOutcome::Refused;
    page.click(REPLACE_KEY);
    page.type_in("s3-access-key-id", "AKIAFAKEKEY");
    page.type_in("s3-secret-access-key", "secret");
    page.app.host.line.hold("use_access_key");

    let calls = page.press(budgets::person_press("save_checks_the_key"), "s3-key-save");
    page.answer(budgets::sync_page_key_refused(), "use_access_key");

    assert_eq!(calls, [RecordedCall::new("use_access_key", "AKIAFAKEKEY")]);
    assert!(page.shows("sheet"));
    page.window.activate_accessibility();
    let field = page.window.read_aria().into_iter().find(|aria| aria["label"] == "Access key ID");
    assert_eq!(field.expect("the sheet keeps its field")["value"], "AKIAFAKEKEY");
    assert!(page.says("Check the access key ID and secret access key."));
    assert_eq!(page.window.focused_aria()["label"], "Secret access key");
    page.finish();
}

#[gpui::test]
async fn a_code_asked_for_before_the_person_left_shows_no_view_later(_cx: &mut TestAppContext) {
    let mut page = Page::library(fixture::s3()).await;
    page.app.host.line.hold("generate_restore_code");
    page.click("library-sync");
    page.click("settings-pane-0");

    page.answer(budgets::sync_page_late_restore_code(), "generate_restore_code");

    assert!(!page.says("Show"));
    page.finish();
}

#[gpui::test]
async fn a_second_of_the_countdown_renders_one_leaf(_cx: &mut TestAppContext) {
    let mut page = Page::library(fixture::pending()).await;
    // A page with a running countdown never settles, so the test hands on each answer and
    // draws each frame itself.
    page.window.click("library-sync");
    page.app.cx.run_until_parked();
    while page.app.host.line.hand_on_next() {
        page.app.cx.run_until_parked();
    }
    loop {
        page.window.visual.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        page.app.cx.run_until_parked();
        if page.app.take_work().values().all(|window| window.draws == 0) {
            break;
        }
    }
    assert!(page.says("Resuming in 42 seconds."));
    page.app.take_work();

    page.app.cx.executor().advance_clock(Duration::from_secs(1));
    page.app.cx.run_until_parked();
    let second = page.app.take_work();

    budgets::sync_page_countdown_second().check(&second).unwrap_or_else(|error| panic!("{error}"));
    let restored: Vec<_> = second.values().flat_map(|window| window.renders.keys()).collect();
    assert!(restored.iter().any(|view| view.ends_with("SyncCountdown")), "{restored:?}");
    assert!(page.says("Resuming in 41 seconds."));
    page.finish();
}
