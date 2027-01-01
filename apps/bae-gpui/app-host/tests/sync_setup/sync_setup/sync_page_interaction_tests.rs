//! The Sync page that *Sync* opens in the Settings window's Library pane.

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use bae_gpui::{updates::release_page_check_for_test, RootView};
use bae_gpui_app_host::component_window::{enabled, tab_to};
use bae_gpui_app_test_support::{click, HarnessWindow};
use bae_gpui_bae_kit::{
    BridgeAccessKeyOutcome, BridgeError, BridgeStorageSetupStep, BridgeStoredAt,
    BridgeSyncStatusSnapshot, BridgeSyncTone,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::{sync_shown, FakeBridgeHost, FakeLibrary, FakeSetupReport, RecordedCall};
use bae_gpui_fixtures::settings::{
    kept_library::COMPUTER, library, sync_page as fixture, sync_setup,
};
use bae_gpui_work_budgets::{self as budgets, WorkBudget};
use gpui::{Modifiers, MouseButton, TestAppContext};

use crate::FakeApp;

/// The calls of core that the page makes.
const PAGE_CALLS: [&str; 5] = [
    "generate_restore_code",
    "retry_now",
    "use_access_key",
    "dismiss_undone_storage_setup",
    "sign_in_again",
];

/// The restore code that the fake core answers with.
const RESTORE_CODE: &str = "SETU-PCOD-E001";

const REPLACE_KEY: &str = "sync-cloud-home-replace-key";

/// The line of a call that failed inside bae.
const FAILURE: &str = "Something went wrong.";

/// Where a library that another computer keeps is stored.
fn on_anas_mac() -> BridgeStoredAt {
    BridgeStoredAt::Computer { name: COMPUTER.into() }
}

/// The Settings window on its Library pane.
struct Page {
    app: FakeApp,
    window: HarnessWindow,
}

impl Page {
    /// The Library pane over `host`'s library.
    async fn library(host: FakeBridgeHost) -> Self {
        Self::over(FakeApp::open(host).await)
    }

    /// [`Self::library`] in `app`.
    fn over(mut app: FakeApp) -> Self {
        app.settle().expect("the library opens");
        let mut window = app.open_companion(RootView::show_settings);
        window.click("settings-pane-1");
        app.settle().expect("the Library pane opens");
        Self { app, window }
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

    /// Clicks `id` in the main window and holds the app's work to `budget`. The names of the
    /// calls of core that the click made.
    fn press_main(&mut self, budget: WorkBudget, id: &'static str) -> Vec<String> {
        let before = self.app.host.line.calls().len();
        self.app.counted(budget, |app| app.window.click(id));
        self.app.host.line.calls().split_off(before).into_iter().map(|call| call.name).collect()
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
    assert!(page.says("a1b2c3d4e5f6"), "the page shows the key's ID");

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

mod update_needed_names_the_other_device_and_offers_update {
    use super::*;

    #[gpui::test]
    async fn off_in_a_development_build(_cx: &mut TestAppContext) {
        let mut page = Page::open(fixture::newer_library()).await;

        assert!(
            page.says("Another device uses a newer bae. Update this one to keep syncing with it.")
        );
        assert!(!enabled(&mut page.window, "Update…"));
        page.finish();
    }

    #[gpui::test]
    async fn by_press_and_keyboard(_cx: &mut TestAppContext) {
        let opened = Rc::new(RefCell::new(Vec::new()));
        let recorded = opened.clone();
        let app = FakeApp::open_updating(fixture::newer_library(), |cx| {
            release_page_check_for_test(recorded, cx)
        })
        .await;
        let mut page = Page::over(app);
        page.click("library-sync");

        let calls = page.press(budgets::sync_page_update(), "sync-fix");

        assert_eq!(calls, []);
        assert_eq!(opened.borrow().len(), 1);
        page.window.visual.update(|window, _| window.activate_window());
        tab_to(&mut page.app, &mut page.window, "Update…");
        page.app.counted(budgets::sync_page_update(), |_| page.window.press_space());
        assert_eq!(opened.borrow().len(), 2);
        page.finish();
    }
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
    page.click_main("ask-to-reset");

    let calls = page.press_main(budgets::sync_page_reset(), "alert-answer-0");

    let order: Vec<_> = calls
        .iter()
        .map(String::as_str)
        .filter(|name| ["close_library", "confirm_reset"].contains(name))
        .collect();
    assert_eq!(order, ["close_library", "confirm_reset"]);
    assert!(!page.main_says("Another copy of bae replaced this computer in the library."));
    page.app.assert_library_shows();
    page.finish();
}

/// Open the reset screen from the Sync page of a library stored at `from`, whose data there is
/// damaged: it says `line`.
async fn reset_screen_of_damaged_data_says(from: BridgeStoredAt, line: &str) {
    let mut page = Page::open(fixture::damaged_data(from)).await;

    let calls = page.press(budgets::sync_page_reset_screen(), "sync-fix");

    assert_eq!(calls, []);
    assert!(page.main_says(line), "{line}");
    assert!(!page.main_says("Another copy of bae replaced this computer in the library."));
    page.finish();
}

mod reset_screen_says_why_sync_stopped {
    use super::*;

    #[gpui::test]
    async fn damaged_data_in_the_cloud(_cx: &mut TestAppContext) {
        let line = "Some of the library’s data in the cloud is damaged and cannot be used.";
        reset_screen_of_damaged_data_says(BridgeStoredAt::Cloud, line).await;
    }

    #[gpui::test]
    async fn damaged_data_on_another_computer(_cx: &mut TestAppContext) {
        let line = "Some of the library’s data on Ana’s Mac is damaged and cannot be used.";
        reset_screen_of_damaged_data_says(on_anas_mac(), line).await;
    }

    #[gpui::test]
    async fn damaged_data_on_this_computer(_cx: &mut TestAppContext) {
        let line = "Some of the library’s data in the shared copy is damaged and cannot be used.";
        reset_screen_of_damaged_data_says(BridgeStoredAt::ThisComputer, line).await;
    }
}

/// Open the restore screen from the Sync page of a library stored at `from`: it says that the
/// restore loads the library from `place`.
async fn restore_screen_loads_from(from: BridgeStoredAt, place: &str) {
    let mut page = Page::open(fixture::new_restore_code(from)).await;

    page.click("sync-fix");

    let warning = format!(
        "Restoring loads the library from {place} again with your current restore code, and \
         discards edits on this device that have not synced."
    );
    assert!(page.main_says(&warning), "{warning}");
    page.finish();
}

mod restore_screen_names_where_the_library_is_stored {
    use super::*;

    #[gpui::test]
    async fn in_the_cloud(_cx: &mut TestAppContext) {
        restore_screen_loads_from(BridgeStoredAt::Cloud, "the cloud").await;
    }

    #[gpui::test]
    async fn on_another_computer(_cx: &mut TestAppContext) {
        restore_screen_loads_from(on_anas_mac(), "Ana’s Mac").await;
    }

    #[gpui::test]
    async fn on_this_computer(_cx: &mut TestAppContext) {
        restore_screen_loads_from(BridgeStoredAt::ThisComputer, "the shared copy").await;
    }
}

#[gpui::test]
async fn back_from_the_restore_screen_opens_the_library_again(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::new_restore_code(BridgeStoredAt::Cloud)).await;
    page.click("sync-fix");
    assert!(page.main_says("Restore this library"));

    let calls = page.press_main(budgets::sync_page_restore_cancel(), "welcome-code-cancel");

    assert!(calls.iter().any(|name| name == "open_library"), "{calls:?}");
    assert!(!page.main_says("Restore this library"));
    page.finish();
}

/// A fix that closes the library is pressed in the window that shows the library, so the page
/// and its button go as the close starts.
#[gpui::test]
async fn a_fix_that_closes_the_library_takes_the_page_with_it(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(fixture::new_restore_code(BridgeStoredAt::Cloud)).await;
    app.settle().expect("the library opens");
    let window = app.open_companion(RootView::show_settings);
    let mut page = Page { app, window };
    page.click("settings-pane-1");
    page.click("library-sync");

    let calls = page.press(budgets::sync_fix_closes_library(), "sync-fix");

    assert_eq!(calls, []);
    assert!(page.main_says("Restore this library"));
    assert!(page.says("No library loaded"));
    assert!(!page.shows("sync-fix"));
    page.finish();
}

#[gpui::test]
async fn dismiss_removes_the_undone_setup_notice(_cx: &mut TestAppContext) {
    let mut page = Page::open(library::not_synced()).await;
    page.app.host.opened_settings().sync().set_status(fixture::undone_setup());
    page.app.settle().expect("the status arrives");
    assert!(page.says("Setup stopped"));
    assert!(page.says("Your music stayed on this computer."));

    let calls = page.press(
        budgets::person_press("dismiss_removes_the_undone_setup_notice"),
        "undone-setup-dismiss",
    );

    assert_eq!(calls, [RecordedCall::new("dismiss_undone_storage_setup", "1")]);
    assert!(!page.says("Setup stopped"));
    page.finish();
}

/// Has the next storage run report that it is connecting.
fn report_a_connecting_setup(page: &mut Page) {
    page.app.host.opened_settings().sync().replies.lock().unwrap().setup_report =
        Some(FakeSetupReport {
            progress: sync_setup::progress(BridgeStorageSetupStep::Connecting),
            past_cancel: false,
        });
}

#[gpui::test]
async fn sign_in_again_connects_the_recorded_storage(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::signed_out_dropbox()).await;
    report_a_connecting_setup(&mut page);
    page.app.host.line.hold("sign_in_again");

    let calls = page
        .press(budgets::person_press("sign_in_again_connects_the_recorded_storage"), "sync-fix");

    assert_eq!(calls, [RecordedCall::new("sign_in_again", "")]);
    assert!(page.says("Connecting and checking your cloud home…"));
    page.answer(budgets::sync_page_signed_in(), "sign_in_again");
    assert!(page.says("Synced"));
    assert!(!page.says("Sign in to Dropbox…"));
    page.finish();
}

#[gpui::test]
async fn a_failed_sign_in_says_why(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::signed_out_dropbox()).await;
    report_a_connecting_setup(&mut page);
    page.app.host.opened_settings().sync().replies.lock().unwrap().setup =
        Err(BridgeError::internal("the provider refused the sign-in"));
    page.app.host.line.hold("sign_in_again");
    page.click("sync-fix");

    page.answer(budgets::sync_page_sign_in_failed(), "sign_in_again");

    assert!(page.says(FAILURE));
    assert!(page.says("Sign in to Dropbox…"), "the person can try again");
    page.finish();
}

/// A sign-in counts from the press until its call waits for core, and again while the page
/// takes its answer.
#[gpui::test]
async fn counts_from_the_press(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::signed_out_dropbox()).await;
    report_a_connecting_setup(&mut page);
    page.app.host.opened_settings().sync().replies.lock().unwrap().setup =
        Err(BridgeError::internal("the provider refused the sign-in"));
    page.app.host.line.hold("sign_in_again");
    let root = page.app.root;
    let unanswered = move |app: &FakeApp| {
        let count = root.read_with(&app.cx, |root, _| root.unanswered_reads());
        count.expect("the main window is open")
    };
    page.app.take_work();

    let at = page.window.visual.debug_bounds("sync-fix").expect("the fix's button").center();
    // Sent in one update, so that the count is read before the app runs the sign-in.
    page.window.visual.update(|window, cx| {
        click(at, MouseButton::Left, Modifiers::none(), 1, window, cx);
    });
    assert_eq!(unanswered(&page.app), 2, "the sign-in and the first read of its progress");
    page.app.settle().expect("the sign-in waits for core");
    assert_eq!(unanswered(&page.app), 0);
    let press = budgets::person_press("counts_from_the_press");
    press.check(&page.app.take_work()).unwrap_or_else(|error| panic!("{error}"));

    page.answer(budgets::sync_page_sign_in_failed(), "sign_in_again");
    assert_eq!(unanswered(&page.app), 0);
    assert!(page.says(FAILURE));
    page.finish();
}

/// Has core answer as a setup begins: it names the setup, and offers no fix.
fn report_setting_up(page: &mut Page) {
    let setting_up = BridgeSyncStatusSnapshot {
        shown: sync_shown("core.sync.setting_up_storage", BridgeSyncTone::Neutral),
        setup_running: true,
        ..fixture::syncing()
    };
    page.app.counted(budgets::sync_page_setting_up(), |app| {
        app.host.opened_settings().sync().set_status(setting_up)
    });
}

#[gpui::test]
async fn sign_in_runs_through_its_setup(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::signed_out_dropbox()).await;
    report_a_connecting_setup(&mut page);
    page.app.host.line.hold("sign_in_again");
    let before = page.app.host.line.calls().len();
    page.click("sync-fix");
    assert!(!enabled(&mut page.window, "Sign in to Dropbox…"));

    report_setting_up(&mut page);

    assert!(page.says("Setting up sync…"));
    assert!(!page.says("Sign in to Dropbox…"));
    assert!(page.says("Connecting and checking your cloud home…"));
    page.answer(budgets::sync_page_signed_in(), "sign_in_again");
    assert!(page.says("Synced"));
    assert!(!page.says("Connecting and checking your cloud home…"));
    assert_eq!(page.calls_since(before), [RecordedCall::new("sign_in_again", "")]);
    page.finish();
}

#[gpui::test]
async fn a_sign_in_that_fails_after_its_fix_leaves_says_why(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::signed_out_dropbox()).await;
    report_a_connecting_setup(&mut page);
    page.app.host.opened_settings().sync().replies.lock().unwrap().setup =
        Err(BridgeError::internal("the provider refused the sign-in"));
    page.app.host.line.hold("sign_in_again");
    page.click("sync-fix");
    report_setting_up(&mut page);

    page.answer(budgets::sync_page_sign_in_failed(), "sign_in_again");

    assert!(page.says(FAILURE));
    assert!(!page.says("Connecting and checking your cloud home…"));
    page.finish();
}

/// A second press replaces the first, whose failure arrives while the second runs.
#[gpui::test]
async fn a_replaced_retry_shows_no_failure(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::offline()).await;
    page.app.host.line.hold("retry_now");
    page.click("sync-fix");
    page.click("sync-fix");
    page.app.host.line.refuse_next("retry_now", BridgeError::internal("no route"));
    page.app.host.line.release("retry_now");

    assert!(page.app.host.line.hand_on("retry_now"), "the first press's call answers");
    page.app.cx.run_until_parked();
    page.window.visual.run_until_parked();

    assert!(!page.says(FAILURE));
    page.app.settle().expect("the second press's call answers");
    assert!(!page.says(FAILURE));
    page.finish();
}

#[gpui::test]
async fn cancel_closes_the_key_sheet(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;
    page.click(REPLACE_KEY);

    let calls = page.press(budgets::person_press("cancel_closes_the_key_sheet"), "s3-key-cancel");

    assert_eq!(calls, []);
    assert!(!page.shows("sheet"));
    page.finish();
}

#[gpui::test]
async fn cancel_ends_the_key_check(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;
    // The fake asserts, as it answers `Cancelled`, that the check was cancelled.
    page.app.host.opened_settings().sync().replies.lock().unwrap().access_key =
        BridgeAccessKeyOutcome::Cancelled;
    page.click(REPLACE_KEY);
    page.type_in("s3-access-key-id", "AKIAFAKEKEY");
    page.type_in("s3-secret-access-key", "secret");
    page.app.host.line.hold("use_access_key");
    page.click("s3-key-save");
    assert!(page.says("Checking the key…"));

    let calls = page.press(budgets::person_press("cancel_ends_the_key_check"), "s3-key-cancel");
    page.answer(budgets::sync_page_cancelled_key_check(), "use_access_key");

    assert_eq!(calls, []);
    assert!(!page.shows("sheet"));
    page.finish();
}

#[gpui::test]
async fn leaving_the_sync_page_drops_the_restore_code(_cx: &mut TestAppContext) {
    let mut page = Page::open(fixture::s3()).await;
    page.click("restore-code-show");
    assert!(page.says(RESTORE_CODE));
    page.click("settings-back");
    let before = page.app.host.line.calls().len();

    page.click("library-sync");

    assert_eq!(page.calls_since(before), [RecordedCall::new("generate_restore_code", "")]);
    assert!(!page.says(RESTORE_CODE), "the code is shown in part again");
    page.finish();
}

/// A setup that bae finishes on its own, whose status can arrive before the recorded storage.
#[gpui::test]
async fn the_page_follows_a_running_setup_to_its_storage(_cx: &mut TestAppContext) {
    let mut page = Page::library(library::not_synced()).await;
    let running = BridgeSyncStatusSnapshot { setup_running: true, ..fixture::syncing() };
    page.app.host.opened_settings().sync().set_status(running);
    page.app.settle().expect("the status arrives");
    let before = page.app.host.line.calls().len();
    page.click("library-sync");
    assert_eq!(page.calls_since(before), [], "a code names storage, and none is recorded");

    page.app.host.opened_settings().sync().set_status(fixture::syncing());
    page.app.settle().expect("the setup ends");
    assert!(!page.says("Set up sync…"), "the status says the library has a cloud home");

    page.app.host.opened_settings().sync().set_connected(fixture::dropbox_location(), None);
    page.app.settle().expect("the storage is recorded");
    assert_eq!(page.calls_since(before), [RecordedCall::new("generate_restore_code", "")]);
    assert!(page.says("Show"));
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
    assert!(restored.iter().any(|view| view.ends_with("CountdownLine")), "{restored:?}");
    assert!(page.says("Resuming in 41 seconds."));
    page.finish();
}
