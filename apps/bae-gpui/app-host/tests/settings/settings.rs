//! The Settings window over the fake core.

use std::{cell::RefCell, rc::Rc};

use bae_gpui::{updates::release_page_check_for_test, RootView};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, RecordedCall};
use bae_gpui_settings_window::BuildStamp;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use crate::FakeApp;

/// The view of the window's pane list, for a budget that says it does not render.
const PANE_LIST: &str = "bae_gpui_settings_window::settings_sidebar_view::SettingsSidebarView";

/// The app with the fake core's library open and its Settings window over it.
struct Settings {
    app: FakeApp,
    window: HarnessWindow,
}

impl Settings {
    async fn open(library: FakeLibrary) -> Self {
        Self::open_in(library, "en-US").await
    }

    async fn open_in(library: FakeLibrary, language: &'static str) -> Self {
        let app = FakeApp::open_in(FakeBridgeHost::with_library(library), language).await;
        app.settle().expect("the library opens");
        Self::over(app)
    }

    /// [`Self::open`] in the build that `build` names.
    async fn open_built(library: FakeLibrary, build: BuildStamp) -> Self {
        let host = FakeBridgeHost::with_library(library);
        let app = FakeApp::open_built(host, "en-US", build).await;
        app.settle().expect("the library opens");
        Self::over(app)
    }

    /// [`Self::open`] in a release that bae cannot replace, and the addresses that its update
    /// controls open.
    async fn open_updating(library: FakeLibrary) -> (Self, Rc<RefCell<Vec<String>>>) {
        let opened = Rc::new(RefCell::new(Vec::new()));
        let recorded = opened.clone();
        let host = FakeBridgeHost::with_library(library);
        let app =
            FakeApp::open_updating(host, |cx| release_page_check_for_test(recorded, cx)).await;
        app.settle().expect("the library opens");
        (Self::over(app), opened)
    }

    /// The Settings window over `app`, whose library is open.
    fn over(mut app: FakeApp) -> Self {
        let window = app.open_companion(RootView::show_settings);
        Self { app, window }
    }

    /// Sends `input` to the Settings window and holds its work to `budget`.
    fn interaction(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        let window = &mut self.window;
        self.app.counted(budget, |_| input(window));
    }

    /// Selects a pane with its sidebar row.
    fn show_page(&mut self, row: &'static str) {
        self.window.click(row);
        self.app.settle().expect("the pane opens");
    }

    /// [`Self::interaction`], with the calls that it makes of core: its writes,
    /// and any read that it starts or ends. An open read asking for its next
    /// value is neither.
    fn calls_of(
        &mut self,
        budget: WorkBudget,
        input: impl FnOnce(&mut HarnessWindow),
    ) -> Vec<RecordedCall> {
        let before = self.app.host.line.calls().len();
        self.interaction(budget, input);
        let mut calls = self.app.host.line.calls().split_off(before);
        calls.retain(|call| !call.name.ends_with(".next"));
        calls
    }

    /// Starts the window's accessibility tree, as a screen reader does.
    fn read_aloud(&mut self) {
        self.window.activate_accessibility();
        self.app.settle().expect("the window settles");
    }

    /// [`Self::node_now`] once the app has settled.
    fn node(&mut self, role: &str, label: &str) -> serde_json::Value {
        self.read_aloud();
        self.node_now(role, label)
    }

    /// The accessibility node of the one control with `role` and `label`, also
    /// while the fake core owes an answer, after [`Self::read_aloud`].
    fn node_now(&mut self, role: &str, label: &str) -> serde_json::Value {
        self.app.cx.run_until_parked();
        self.window.accessible_node(role, label)
    }

    /// The value of the pop-up that a screen reader calls `label`.
    fn chosen(&mut self, label: &str) -> serde_json::Value {
        self.node("ComboBox", label)["aria"]["value"].clone()
    }

    fn switched_on(&mut self, label: &str) -> bool {
        self.node("Switch", label)["aria"]["toggled"] == "True"
    }

    /// Opens the pop-up `id` and moves its menu's mark by `keys`.
    fn mark_choice(&mut self, id: &'static str, keys: &str) {
        let budget = WorkBudget::discrete("Open a pop-up menu")
            .allow_draws(3, "the press, the release and the menu taking the keys");
        self.interaction(budget, |window| window.click(id));
        for key in keys.split(' ') {
            let budget = WorkBudget::discrete("Move a pop-up menu's mark");
            self.interaction(budget, |window| window.shortcut(key));
        }
    }

    /// The names of the writes the fake core has taken, in order.
    fn writes(&self, name: &str) -> Vec<String> {
        let calls = self.app.host.line.calls();
        calls.iter().filter(|call| call.name == name).map(|call| call.arguments.clone()).collect()
    }

    fn texts(&mut self) -> Vec<String> {
        self.window.painted_texts().into_iter().map(|(text, _)| text).collect()
    }

    /// How many times the window paints `text`.
    fn painted_count(&mut self, text: &str) -> usize {
        self.texts().iter().filter(|painted| *painted == text).count()
    }

    fn finish(mut self) {
        self.app.close_windows_beside_the_main_one();
        self.app.finish();
    }
}

/// The caption buttons stay inside a narrow window, in a language with long
/// words, and close it.
#[gpui::test]
async fn caption_controls_reachable(_cx: &mut TestAppContext) {
    let mut settings = Settings::open_in(FakeLibrary::new("library-1"), "de-DE").await;
    settings.interaction(WorkBudget::discrete("Narrow the Settings window"), |window| {
        window.resize(size(px(300.), px(600.)));
    });
    let inside = ["window-minimize", "window-zoom", "window-close"].map(|id| {
        let button = settings.window.visual.debug_bounds(id).expect("the window draws the button");
        button.left() >= px(0.) && button.right() <= px(300.) && button.top() >= px(0.)
    });
    assert_eq!(inside, [true; 3]);

    let windows = settings.app.cx.windows().len();
    settings.interaction(WorkBudget::discrete("Close the Settings window"), |window| {
        window.click("window-close");
    });
    assert_eq!(settings.app.cx.windows().len(), windows - 1);
    settings.finish();
}

mod album_detail_write_tests;

mod appearance_settings_tab_tests;

mod appearance_settings_tab_tests_order;

mod cast_settings_interaction_tests;

mod discogs_key_focus_tests;

mod find_online_source_switch_tests;

mod info_tip_tests;

mod library_settings_interaction_tests;

mod mac_settings_import_tests;

mod mac_settings_playback_tests;

mod mac_settings_transfers_tests;

mod playback_settings_interaction_tests;

mod redundant_icons_hidden_tests;

mod save_as_settings_interaction_tests;

mod save_as_settings_interaction_tests_patterns;

mod save_name_field_tests;

mod screen_reader_tests;

mod server_settings_interaction_tests;
mod settings_about_tests;

mod settings_pane_selection_tests;

mod settings_sidebar_tests;

mod settings_window_error_tests;

mod storage_settings_interaction_tests;
