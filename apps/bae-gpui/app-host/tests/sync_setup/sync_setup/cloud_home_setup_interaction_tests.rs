//! The setup sheet that *Set up sync…* opens, over a library with no cloud home.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use bae_gpui::RootView;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeCloudProvider, BridgeError, BridgeErrorCategory,
    BridgeStorageFailure, BridgeStorageSetupStep, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PreparedLibrary, RestoreCodeReveal};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeLibrary, FakeSetupReport, FakeSyncReplies, RecordedCall,
};
use bae_gpui_fixtures::settings::sync_setup as fixture;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices,
    restore_code_printing::RestoreCodePrintError, ui_store::UiStore,
};
use bae_gpui_settings_window::{GpuiSettingsSyncSetup, PrintRestoreCode, SyncSetupParts};
use bae_gpui_work_budgets::{self as budgets, WorkBudget};
use gpui::{point, App, AppContext, Bounds, Point, Task, TestAppContext, Window};
use serde_json::Value;

use super::stack::Stack;
use crate::{layer_window::LayerWindow, FakeApp};

const LIST_TITLE: &str = "Set up sync";
const S3_TITLE: &str = "Set up sync: S3-compatible";
const S3_SUMMARY: &str = "S3 storage you manage.";
const DROPBOX_SUMMARY: &str = "A shared folder in your Dropbox.";
const THIS_COMPUTER_TITLE: &str = "Set up sync: This computer";
const THIS_COMPUTER_SUMMARY: &str = "Your devices connect to this computer, with no cloud account.";

/// The calls of core that setting up makes.
const SETUP_CALLS: [&str; 9] = [
    "sign_in",
    "dropbox_shared_folders",
    "create_dropbox_shared_folder",
    "new_storage_setup_run",
    "save_sync_config",
    "setup_oauth_storage",
    "keep_library_here",
    "cancel_storage_setup",
    "generate_restore_code",
];

/// The Settings window with the setup sheet open over its Library pane.
struct Setup {
    app: FakeApp,
    window: HarnessWindow,
}

impl Setup {
    async fn open() -> Self {
        Self::over(fixture::folders()).await
    }

    /// [`Self::open`] over a core whose setup runs report `step` and wait while the test holds
    /// the call that sets up.
    async fn open_reporting(step: BridgeStorageSetupStep) -> Self {
        let host = fixture::over(|replies| {
            let progress = fixture::progress(step);
            replies.setup_report = Some(FakeSetupReport { progress, past_cancel: false });
        });
        Self::over(host).await
    }

    async fn over(host: FakeBridgeHost) -> Self {
        let mut app = FakeApp::open(host).await;
        app.settle().expect("the library opens");
        let mut window = app.open_companion(RootView::show_settings);
        window.click("settings-pane-1");
        app.settle().expect("the Library pane opens");
        window.click("library-set-up-cloud-home");
        app.settle().expect("the sheet opens");
        Self { app, window }
    }

    /// Clicks `id` and holds the window's work to `budget`. The calls of core that the click
    /// made of [`SETUP_CALLS`].
    fn press(&mut self, budget: WorkBudget, id: &'static str) -> Vec<RecordedCall> {
        self.input(budget, |window| window.click(id))
    }

    /// [`Self::press`] for the Escape key.
    fn escape(&mut self, budget: WorkBudget) -> Vec<RecordedCall> {
        self.input(budget, |window| window.shortcut("escape"))
    }

    fn input(
        &mut self,
        budget: WorkBudget,
        input: impl FnOnce(&mut HarnessWindow),
    ) -> Vec<RecordedCall> {
        let before = self.app.host.line.calls().len();
        let window = &mut self.window;
        self.app.counted(budget, |_| input(window));
        self.calls_since(before)
    }

    /// Changes what core answers from here on.
    fn replies(&self, change: impl FnOnce(&mut FakeSyncReplies)) {
        change(&mut self.app.host.opened_settings().sync().replies.lock().unwrap());
    }

    /// Hands on the answer of the held call `name`, and holds the window's work to `budget`.
    fn answer(&mut self, budget: WorkBudget, name: &str) -> Vec<RecordedCall> {
        let before = self.app.host.line.calls().len();
        self.app.counted(budget, |app| app.host.line.release(name));
        self.calls_since(before)
    }

    fn calls_since(&self, before: usize) -> Vec<RecordedCall> {
        let mut calls = self.app.host.line.calls().split_off(before);
        calls.retain(|call| SETUP_CALLS.contains(&call.name.as_str()));
        calls
    }

    fn click(&mut self, id: &'static str) {
        self.window.click(id);
        self.app.settle().expect("the click settles");
    }

    fn continue_to_s3(&mut self) {
        self.click("sync-setup-s3");
        self.click("sync-setup-continue");
    }

    fn continue_to_this_computer(&mut self) {
        self.click("sync-setup-this-computer");
        self.click("sync-setup-continue");
    }

    /// Continues to S3's form and fills it in, which turns Set up on.
    fn fill_s3(&mut self) {
        self.continue_to_s3();
        for (id, text) in [
            ("s3-region", "eu-west-1"),
            ("s3-bucket", "household-music"),
            ("s3-access-key-id", "AKIAEXAMPLE"),
            ("s3-secret-access-key", "secret"),
        ] {
            self.click(id);
            self.window.type_text(text);
            self.app.settle().expect("the field takes the text");
        }
    }

    fn says(&mut self, words: &str) -> bool {
        self.window.painted_words().iter().any(|painted| painted == words)
    }

    fn sheet_open(&mut self) -> bool {
        self.window.visual.debug_bounds("sheet").is_some()
    }

    /// The names of the providers whose radio is on. The window's accessibility tree is active.
    fn selected(&mut self) -> Vec<String> {
        let read = self.window.read_aria();
        let radios = read.iter().filter(|aria| aria["role"] == "RadioButton");
        let on = radios.filter(|aria| aria["toggled"] == "True");
        on.map(|aria| aria["label"].as_str().expect("a radio has a name").to_owned()).collect()
    }

    fn assert_selected(&mut self, summary: &str) {
        let selected = self.selected();
        assert!(selected.len() == 1 && selected[0].ends_with(summary), "{selected:?}");
    }

    /// Each control the sheet reads, in order: its role and name.
    fn controls(&mut self) -> Vec<(String, String)> {
        let tree = self.window.read_in_order();
        let dialog = tree
            .iter()
            .position(|node| node["aria"]["role"] == "Dialog")
            .expect("the sheet is a dialog");
        let controls = tree[dialog..].iter().filter_map(|node| {
            let role = node["aria"]["role"].as_str()?;
            matches!(role, "RadioButton" | "Button" | "DefaultButton")
                .then(|| (role.to_owned(), name(&node["aria"])))
        });
        controls.collect()
    }

    /// The name of the control with the keyboard. The window's accessibility tree is active.
    fn focused(&mut self) -> String {
        name(&self.window.focused_aria())
    }

    fn finish(mut self) {
        self.app.close_windows_beside_the_main_one();
        self.app.finish();
    }
}

fn name(aria: &Value) -> String {
    aria["label"].as_str().unwrap_or_default().to_owned()
}

#[gpui::test]
async fn cancel_on_a_providers_screen_goes_back(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.continue_to_s3();

    let calls =
        setup.press(budgets::person_press("cancel_on_a_providers_screen_goes_back"), "s3-cancel");

    assert_eq!(calls, []);
    assert!(setup.sheet_open());
    assert!(setup.says(LIST_TITLE));
    assert!(!setup.says(S3_TITLE));
    setup.window.activate_accessibility();
    setup.assert_selected(S3_SUMMARY);
    assert!(setup.focused().ends_with(S3_SUMMARY));
    setup.finish();
}

#[gpui::test]
async fn clicking_a_provider_selects_it(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;

    let calls =
        setup.press(budgets::person_press("clicking_a_provider_selects_it"), "sync-setup-s3");

    assert_eq!(calls, []);
    assert!(setup.sheet_open());
    setup.finish();

    let mut setup = Setup::open().await;
    setup.window.activate_accessibility();
    setup.assert_selected(DROPBOX_SUMMARY);
    assert!(setup.focused().ends_with(DROPBOX_SUMMARY));
    let controls = setup.controls();
    let names: Vec<&str> = controls.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Dropbox A shared folder in your Dropbox.",
            "OneDrive A folder in your OneDrive.",
            "S3-compatible S3 storage you manage.",
            "This computer Your devices connect to this computer, with no cloud account.",
            "Cancel",
            "Continue",
        ]
    );
    setup.click("sync-setup-s3");
    setup.assert_selected(S3_SUMMARY);
    setup.finish();
}

#[gpui::test]
async fn continue_opens_the_providers_screen(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.click("sync-setup-s3");

    let calls = setup
        .press(budgets::person_press("continue_opens_the_providers_screen"), "sync-setup-continue");

    assert_eq!(calls, []);
    assert!(setup.says(S3_TITLE));
    assert!(setup.says("Bucket"));
    assert!(setup.says("Set up"));
    setup.finish();
}

#[gpui::test]
async fn cancel_on_the_list_closes_the_sheet(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;

    let calls = setup
        .press(budgets::person_press("cancel_on_the_list_closes_the_sheet"), "sync-setup-cancel");

    assert_eq!(calls, []);
    assert!(!setup.sheet_open());
    assert!(setup.says("Set up sync…"));
    setup.finish();
}

#[gpui::test]
async fn set_up_on_s3_shows_the_restore_code(_cx: &mut TestAppContext) {
    let mut setup = Setup::open_reporting(BridgeStorageSetupStep::Connecting).await;
    setup.fill_s3();
    setup.app.host.line.hold("save_sync_config");
    setup.app.host.line.hold("generate_restore_code");

    let started = setup.press(budgets::person_press("set_up_on_s3_starts_one_run"), "s3-set-up");
    let connected = setup.answer(budgets::cloud_home_setup_connected(), "save_sync_config");
    let shown = setup.answer(budgets::cloud_home_setup_restore_code(), "generate_restore_code");

    assert_eq!(
        started,
        [
            RecordedCall::new("new_storage_setup_run", ""),
            RecordedCall::new("save_sync_config", "household-music, eu-west-1, AKIAEXAMPLE"),
        ]
    );
    assert_eq!(connected, [RecordedCall::new("generate_restore_code", "")]);
    assert_eq!(shown, []);
    assert!(setup.says("Restore code"));
    assert!(setup.says("Done"));
    setup.window.activate_accessibility();
    assert_eq!(setup.focused(), "Done");
    setup.finish();
}

#[gpui::test]
async fn cancel_during_a_setup_brings_the_form_back(_cx: &mut TestAppContext) {
    let mut setup = Setup::open_reporting(BridgeStorageSetupStep::Connecting).await;
    setup.fill_s3();
    setup.app.host.line.hold("save_sync_config");
    setup.click("s3-set-up");

    let budget = budgets::person_press("cancel_during_a_setup_brings_the_form_back");
    let cancelled = setup.press(budget, "sync-setup-cancel");
    assert_eq!(cancelled, [RecordedCall::new("cancel_storage_setup", "")]);
    assert!(setup.says("Cancelling…"));
    setup.answer(budgets::cloud_home_setup_cancelled(), "save_sync_config");

    assert!(!setup.says("Cancelling…"));
    // The form that comes back still has the typed values.
    let again = setup.app.host.line.calls().len();
    setup.click("s3-set-up");
    let calls = setup.calls_since(again);
    assert_eq!(
        calls[1],
        RecordedCall::new("save_sync_config", "household-music, eu-west-1, AKIAEXAMPLE")
    );
    setup.finish();
}

mod done_closes_the_sheet {
    use super::*;

    #[gpui::test]
    async fn on_the_sync_page(_cx: &mut TestAppContext) {
        let mut setup = Setup::open().await;
        setup.fill_s3();
        setup.click("s3-set-up");

        let calls = setup.press(budgets::person_press("done_closes_the_sheet"), "sync-setup-done");

        assert_eq!(calls, []);
        assert!(!setup.sheet_open());
        setup.finish();
    }

    #[gpui::test]
    async fn for_a_caller_outside_the_sync_page(_cx: &mut TestAppContext) {
        let done = Rc::new(Cell::new(0));
        let mut window = open_alone(no_print(), done.clone()).await;
        set_up_s3(&mut window);

        window.input("Press Done", 3, "the press, the release and the closed sheet", |window| {
            window.click("sync-setup-done")
        });

        assert_eq!(done.get(), 1);
        window.close();
    }
}

#[gpui::test]
async fn a_restore_code_that_answers_after_done_shows_on_the_sync_page(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.fill_s3();
    setup.app.host.line.hold("generate_restore_code");
    setup.click("s3-set-up");
    setup.click("sync-setup-done");
    assert!(!setup.says("Show"));

    setup.answer(budgets::sync_page_restore_code(), "generate_restore_code");

    assert!(!setup.sheet_open());
    assert!(setup.says("Show"));
    setup.finish();
}

#[gpui::test]
async fn a_sign_in_that_answers_after_the_sheet_closed_changes_no_view(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.app.host.line.hold("sign_in");
    setup.click("sync-setup-continue");
    setup.click("sync-setup-cancel");
    setup.click("sync-setup-cancel");

    setup.answer(budgets::cloud_home_setup_late_answer(), "sign_in");

    assert!(!setup.sheet_open());
    setup.finish();
}

#[gpui::test]
async fn a_taken_folder_name_says_so(_cx: &mut TestAppContext) {
    let mut setup = Setup::over(fixture::music_name_taken()).await;
    setup.click("sync-setup-continue");
    setup.click("sync-setup-new-folder");
    setup.window.type_text("Music");
    setup.app.settle().expect("the field takes the name");

    setup.app.host.line.hold("create_dropbox_shared_folder");

    let budget = budgets::person_press("a_taken_folder_name_says_so");
    let pressed = setup.press(budget, "folder-create");
    let refused = setup.answer(budgets::cloud_home_setup_folders(), "create_dropbox_shared_folder");

    assert_eq!(pressed, [RecordedCall::new("create_dropbox_shared_folder", "\"Music\"")]);
    assert_eq!(refused, []);
    assert!(setup.says("That name is taken"));
    setup.window.activate_accessibility();
    assert_eq!(setup.focused(), "Folder name");
    setup.finish();
}

#[gpui::test]
async fn a_folder_refused_after_cancel_leaves_the_keys_with_the_providers(
    _cx: &mut TestAppContext,
) {
    let mut setup = Setup::over(fixture::music_name_taken()).await;
    setup.click("sync-setup-continue");
    setup.click("sync-setup-new-folder");
    setup.window.type_text("Music");
    setup.app.settle().expect("the field takes the name");
    setup.app.host.line.hold("create_dropbox_shared_folder");
    setup.click("folder-create");
    setup.app.cx.update(|cx| cx.set_reduce_motion(false));
    setup.app.cx.run_until_parked();

    // The refusal arrives while the folders' page still fades out.
    setup.window.click("sync-setup-cancel");
    setup.app.cx.run_until_parked();
    setup.app.take_work();
    setup.app.host.line.release("create_dropbox_shared_folder");
    assert!(setup.app.host.line.hand_on("create_dropbox_shared_folder"));
    setup.app.cx.run_until_parked();
    let refused = setup.app.take_work();
    budgets::cloud_home_setup_folders().check(&refused).unwrap_or_else(|error| panic!("{error}"));
    setup.app.cx.executor().advance_clock(Duration::from_millis(200));
    setup.window.visual.update(|window, cx| {
        window.simulate_next_frame(cx);
    });
    setup.app.settle().expect("the fade ends");

    setup.window.activate_accessibility();
    let focused = setup.focused();
    assert!(focused.ends_with(DROPBOX_SUMMARY), "{focused:?}");
    setup.escape(budgets::person_press("a_folder_refused_after_cancel"));
    assert!(!setup.sheet_open());
    setup.finish();
}

#[gpui::test]
async fn set_up_on_a_chosen_folder_connects_it(_cx: &mut TestAppContext) {
    let mut setup = Setup::open_reporting(BridgeStorageSetupStep::CheckingLocation).await;
    setup.click("sync-setup-continue");
    setup.click("folder-1");
    setup.app.host.line.hold("setup_oauth_storage");
    setup.app.host.line.hold("generate_restore_code");

    let budget = budgets::person_press("set_up_on_a_chosen_folder_connects_it");
    let started = setup.press(budget, "sync-setup-set-up");
    assert!(setup.says("Checking the folder Music…"));
    let connected = setup.answer(budgets::cloud_home_setup_connected(), "setup_oauth_storage");
    setup.answer(budgets::cloud_home_setup_restore_code(), "generate_restore_code");

    let music = format!("{:?}", fixture::dropbox_folder("Music").location);
    assert_eq!(
        started,
        [
            RecordedCall::new("new_storage_setup_run", ""),
            RecordedCall::new("setup_oauth_storage", &music),
        ]
    );
    assert_eq!(connected, [RecordedCall::new("generate_restore_code", "")]);
    assert!(setup.says("Done"));
    setup.finish();
}

#[gpui::test]
async fn a_setup_that_fails_replaces_the_pickers_reason(_cx: &mut TestAppContext) {
    let not_empty = "Folder occupied";
    let mut setup = Setup::open().await;
    setup.click("sync-setup-continue");
    setup.replies(|replies| {
        replies.setup = Err(fixture::refusal(BridgeStorageFailure::OwnLocationRequired));
    });
    setup.click("folder-1");
    setup.click("sync-setup-set-up");
    assert!(setup.says(not_empty));

    setup.replies(|replies| {
        replies.setup = Err(fixture::refusal(BridgeStorageFailure::Authentication));
    });
    setup.click("folder-2");
    let budget = budgets::person_press("a_setup_that_fails_replaces_the_pickers_reason");
    setup.press(budget, "sync-setup-set-up");

    assert!(!setup.says(not_empty));
    assert!(setup.says("Details"));
    setup.click("sync-setup-look-again");
    assert!(!setup.says("Details"));
    setup.finish();
}

#[gpui::test]
async fn sign_in_after_a_refused_sign_in_signs_in_again(_cx: &mut TestAppContext) {
    let host = fixture::over(|replies| {
        let refused = fixture::refusal(BridgeStorageFailure::ProviderUnavailable);
        replies.sign_in.set(BridgeCloudProvider::Dropbox, vec![Err(refused)]);
    });
    let mut setup = Setup::over(host).await;
    setup.click("sync-setup-continue");
    assert!(!setup.says("Music"));
    setup.replies(|replies| replies.sign_in.set(BridgeCloudProvider::Dropbox, vec![Ok(())]));
    setup.app.host.line.hold("sign_in");

    let budget = budgets::person_press("sign_in_after_a_refused_sign_in_signs_in_again");
    let pressed = setup.press(budget, "sync-setup-sign-in");
    let signed_in = setup.answer(budgets::cloud_home_setup_signed_in(), "sign_in");

    assert_eq!(pressed, [RecordedCall::new("sign_in", "Dropbox")]);
    assert_eq!(signed_in, [RecordedCall::new("dropbox_shared_folders", "()")]);
    assert!(setup.says("Music"));
    setup.finish();
}

#[gpui::test]
async fn look_again_reads_the_folders_again(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.click("sync-setup-continue");
    setup.replies(|replies| {
        let folders = vec![fixture::dropbox_folder("Records")];
        replies.dropbox_folders.set((), vec![Ok(folders)]);
    });
    setup.app.host.line.hold("dropbox_shared_folders");

    let budget = budgets::person_press("look_again_reads_the_folders_again");
    let pressed = setup.press(budget, "sync-setup-look-again");
    let listed = setup.answer(budgets::cloud_home_setup_folders(), "dropbox_shared_folders");

    assert_eq!(pressed, [RecordedCall::new("dropbox_shared_folders", "()")]);
    assert_eq!(listed, []);
    assert!(setup.says("Records"));
    assert!(!setup.says("Photos"));
    setup.window.activate_accessibility();
    assert_eq!(setup.focused(), "Cancel");
    setup.finish();
}

#[gpui::test]
async fn a_long_folder_list_scrolls(_cx: &mut TestAppContext) {
    let host = fixture::over(|replies| {
        let folders = (1..=40).map(|number| fixture::dropbox_folder(&format!("Folder {number}")));
        replies.dropbox_folders.set((), vec![Ok(folders.collect())]);
    });
    let mut setup = Setup::over(host).await;
    setup.click("sync-setup-continue");
    assert!(setup.says("Folder 1"));
    assert!(!setup.says("Folder 40"));

    let window = setup.window.visual.update(|window, _| window.viewport_size());
    let sheet = setup.window.visual.debug_bounds("sheet").expect("the sheet is open");
    let inside = Bounds::new(Point::default(), window);
    assert!(sheet.is_contained_within(&inside), "{sheet:?} in a window of {window:?}");
    for button in ["sync-setup-set-up", "sync-setup-cancel"] {
        let bounds = setup.window.visual.debug_bounds(button).expect("the button is drawn");
        assert!(bounds.is_contained_within(&sheet), "{button} is outside the sheet");
    }

    let list = setup.window.visual.debug_bounds("folder-1").expect("a folder is drawn").center();
    let budget = WorkBudget::discrete("Scroll the folders to the end");
    setup.input(budget, |window| window.wheel(list, point(0., -100.)));
    assert!(setup.says("Folder 40"));
    assert!(!setup.says("Folder 1"));
    setup.finish();
}

#[gpui::test]
async fn escape_on_a_providers_screen_goes_back_and_then_closes(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.continue_to_s3();

    let back = setup.escape(budgets::person_press("escape_goes_back"));
    assert!(setup.says(LIST_TITLE));
    let closed = setup.escape(budgets::person_press("escape_closes"));

    assert_eq!((back, closed), (vec![], vec![]));
    assert!(!setup.sheet_open());
    setup.finish();
}

#[gpui::test]
async fn escape_after_opening_a_folder_goes_back(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.click("sync-setup-onedrive");
    setup.click("sync-setup-continue");
    setup.click("folder-open-0");

    setup.escape(budgets::person_press("escape_after_opening_a_folder_goes_back"));

    assert!(setup.says(LIST_TITLE));
    setup.finish();
}

#[gpui::test]
async fn escape_on_the_restore_code_does_nothing(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.fill_s3();
    setup.click("s3-set-up");

    let calls = setup.escape(budgets::person_press("escape_on_the_restore_code_does_nothing"));

    assert_eq!(calls, []);
    assert!(setup.sheet_open());
    assert!(setup.says("Done"));
    setup.finish();
}

/// The sheet over its own window. `print` answers Print, and `done` counts Done.
async fn open_alone(print: PrintRestoreCode, done: Rc<Cell<usize>>) -> LayerWindow<Stack> {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let library = Arc::new(FakeLibrary::new("library-1"));
    let handle = app.host.prepared(library).open(false).unwrap();
    LayerWindow::open_in(app, "en-US", move |parts, window, cx| {
        let alert = cx.new(AppErrorAlert::new);
        let shown = cx.new(|cx| {
            let (stack, strings) = (parts.stack.clone(), parts.strings.clone());
            ErrorAlert::new(alert.clone(), stack, strings, window, cx)
        });
        let setup = SyncSetupParts::new(
            LibrarySessionHandle::sync(handle.as_ref()),
            handle.cloud_sync_setup(),
            print,
            parts.stack.downgrade(),
            cx.new(|cx| UiStore::new(alert, cx)),
            cx.new(|_| RestoreCodeReveal::default()),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            UnansweredCount::default(),
            parts.theme.clone(),
            parts.strings.clone(),
        );
        let counted = move |_: &mut Window, _: &mut App| done.set(done.get() + 1);
        GpuiSettingsSyncSetup::open(setup, counted, window, cx);
        Stack::new(parts).keeping(shown)
    })
    .await
}

/// Chooses S3 in `window`, fills its form and sets it up, which ends on the restore code.
fn set_up_s3(window: &mut LayerWindow<Stack>) {
    for id in ["sync-setup-s3", "sync-setup-continue"] {
        window.component.input.click(id);
        window.component.app.settle().expect("S3's form opens");
    }
    for (id, text) in [
        ("s3-region", "eu-west-1"),
        ("s3-bucket", "household-music"),
        ("s3-access-key-id", "AKIAEXAMPLE"),
        ("s3-secret-access-key", "secret"),
    ] {
        window.component.input.click(id);
        window.component.input.type_text(text);
    }
    window.component.input.click("s3-set-up");
    window.component.app.settle().expect("the storage is set up");
}

fn no_print() -> PrintRestoreCode {
    Rc::new(|_, _, _, _| unreachable!("the test presses no Print"))
}

#[gpui::test]
async fn this_computers_step_says_what_to_know_and_cancel_goes_back(_cx: &mut TestAppContext) {
    let mut setup = Setup::open().await;
    setup.click("sync-setup-this-computer");

    let budget = budgets::person_press("continue_opens_this_computers_step");
    let calls = setup.press(budget, "sync-setup-continue");

    assert_eq!(calls, []);
    setup.window.activate_accessibility();
    assert!(setup.says(THIS_COMPUTER_TITLE));
    let words = setup.window.painted_words().join(" ");
    for known in ["this computer is awake", "on this computer alone", "If you lose this computer"] {
        assert!(words.contains(known), "{known:?} in {words}");
    }
    assert_eq!(setup.focused(), "Set up");

    let budget = budgets::person_press("cancel_on_this_computers_step_goes_back");
    let calls = setup.press(budget, "sync-setup-cancel");
    assert_eq!(calls, []);
    assert!(setup.says(LIST_TITLE));
    setup.assert_selected(THIS_COMPUTER_SUMMARY);
    setup.finish();
}

#[gpui::test]
async fn set_up_on_this_computer_shows_the_restore_code(_cx: &mut TestAppContext) {
    let mut setup = Setup::open_reporting(BridgeStorageSetupStep::CreatingStore).await;
    setup.continue_to_this_computer();
    setup.app.host.line.hold("keep_library_here");
    setup.app.host.line.hold("generate_restore_code");

    let budget = budgets::person_press("set_up_on_this_computer_shows_the_restore_code");
    let started = setup.press(budget, "sync-setup-set-up");
    assert!(setup.says("Creating the shared copy on this computer…"));
    let connected = setup.answer(budgets::cloud_home_setup_connected(), "keep_library_here");
    let shown = setup.answer(budgets::cloud_home_setup_restore_code(), "generate_restore_code");

    let calls = ["new_storage_setup_run", "keep_library_here"];
    assert_eq!(started, calls.map(|name| RecordedCall::new(name, "")));
    assert_eq!(connected, [RecordedCall::new("generate_restore_code", "")]);
    assert_eq!(shown, []);
    assert!(setup.says("Done"));
    setup.finish();
}

#[gpui::test]
async fn cancel_while_this_computer_sets_up_brings_its_step_back(_cx: &mut TestAppContext) {
    let mut setup = Setup::open_reporting(BridgeStorageSetupStep::CreatingStore).await;
    setup.continue_to_this_computer();
    setup.app.host.line.hold("keep_library_here");
    setup.click("sync-setup-set-up");

    let budget = budgets::person_press("cancel_while_this_computer_sets_up");
    let cancelled = setup.press(budget, "sync-setup-cancel");
    setup.answer(budgets::cloud_home_setup_cancelled(), "keep_library_here");

    assert_eq!(cancelled, [RecordedCall::new("cancel_storage_setup", "")]);
    assert!(setup.says(THIS_COMPUTER_TITLE));
    assert!(setup.says("Set up"));
    setup.finish();
}

#[gpui::test]
async fn a_full_disk_says_that_this_computer_has_no_space(_cx: &mut TestAppContext) {
    let full = BridgeError::diagnostic(BridgeErrorCategory::DiskFull, "disk full");
    let host = fixture::over(|replies| replies.setup = Err(full));
    let mut setup = Setup::over(host).await;
    setup.continue_to_this_computer();

    let budget = budgets::person_press("a_full_disk_says_that_this_computer_has_no_space");
    setup.press(budget, "sync-setup-set-up");

    assert!(setup.says("Could not create the shared copy"));
    assert!(setup.says("There is no space left on this computer."));
    assert!(setup.says("Details"));
    setup.replies(|replies| replies.setup = Ok(()));
    setup.click("sync-setup-set-up");
    assert!(!setup.says("Could not create the shared copy"));
    assert!(setup.says("Done"));
    setup.finish();
}

#[gpui::test]
async fn a_print_that_fails_says_so_in_the_alert(_cx: &mut TestAppContext) {
    let printed = Rc::new(RefCell::new(Vec::new()));
    let asked = printed.clone();
    let print: PrintRestoreCode = Rc::new(move |code, _, _, _| {
        asked.borrow_mut().push(code.to_owned());
        Task::ready(Err(RestoreCodePrintError::NoPrintService("no portal".into())))
    });
    let mut window = open_alone(print, Rc::default()).await;
    set_up_s3(&mut window);

    window.input("Press Print", 3, "the press, the release and the alert", |window| {
        window.click("restore-code-print")
    });

    assert_eq!(*printed.borrow(), ["SETU-PCOD-E001"]);
    window.component.input.activate_accessibility();
    let message = window.component.input.alert_message().expect("the window shows an alert");
    assert_eq!(message, "Check that the print portal for your desktop is running, then try again.");
    window.close();
}

/// The draws of a fade after its first pose, on a display that draws a frame each `frame`.
async fn fade_draws(frame: Duration) -> usize {
    let mut setup = Setup::open().await;
    setup.click("sync-setup-s3");
    setup.app.cx.update(|cx| cx.set_reduce_motion(false));
    setup.app.cx.run_until_parked();
    setup.window.click("sync-setup-continue");
    setup.app.cx.run_until_parked();
    setup.app.take_work();
    let mut draws = 0;
    loop {
        setup.app.cx.executor().advance_clock(frame);
        setup.window.visual.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        setup.app.cx.run_until_parked();
        let drawn: usize = setup.app.take_work().values().map(|window| window.draws).sum();
        if drawn == 0 {
            break;
        }
        draws += drawn;
    }
    setup.finish();
    draws
}

#[gpui::test]
async fn a_change_of_step_fades_at_60_hz(_cx: &mut TestAppContext) {
    assert_eq!(fade_draws(Duration::from_nanos(16_666_666)).await, 10);
}

#[gpui::test]
async fn a_change_of_step_fades_at_120_hz(_cx: &mut TestAppContext) {
    assert_eq!(fade_draws(Duration::from_nanos(8_333_333)).await, 19);
}
