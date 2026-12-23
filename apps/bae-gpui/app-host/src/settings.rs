//! The Settings window over the fake core.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;

use super::FakeApp;

/// The app with the fake core's library open and its Settings window over it.
struct Settings {
    app: FakeApp,
    window: HarnessWindow,
    /// This computer's preferences.
    preferences: tempfile::TempDir,
}

impl Settings {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    async fn open(library: FakeLibrary) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
        app.settle().expect("the library opens");
        let preferences = tempfile::tempdir().expect("make the preferences folder");
        let window = app.open_settings(preferences.path()).await;
        Self { app, window, preferences }
    }

    /// Sends `input` to the Settings window and holds its work to `budget`.
    fn interaction(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        let window = &mut self.window;
        self.app.counted(budget, |_| input(window));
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
        let tree = self.window.tree();
        let mut found = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["role"] == role && node["aria"]["label"] == label);
        let node = found.next().unwrap_or_else(|| panic!("No {role} named {label}: {tree}"));
        assert!(found.next().is_none(), "More than one {role} is named {label}: {tree}");
        node.clone()
    }

    /// The names of the writes the fake core has taken, in order.
    fn writes(&self, name: &str) -> Vec<String> {
        let calls = self.app.host.line.calls();
        calls.iter().filter(|call| call.name == name).map(|call| call.arguments.clone()).collect()
    }

    fn texts(&mut self) -> Vec<String> {
        self.window.painted_texts().into_iter().map(|(text, _)| text).collect()
    }

    fn finish(mut self) {
        // The Settings window has no question to ask before it closes.
        let main = self.app.root.window_id();
        for window in self.app.cx.windows() {
            if window.window_id() != main {
                let closed = window.update(&mut self.app.cx, |_, window, _| window.remove_window());
                closed.expect("the Settings window is open");
            }
        }
        self.app.finish();
    }
}

#[path = "settings/album_detail_write_tests.rs"]
mod album_detail_write_tests;

#[path = "settings/appearance_settings_tab_tests.rs"]
mod appearance_settings_tab_tests;

#[path = "settings/appearance_settings_tab_tests_order.rs"]
mod appearance_settings_tab_tests_order;

#[path = "settings/settings_pane_selection_tests.rs"]
mod settings_pane_selection_tests;

#[path = "settings/settings_window_error_tests.rs"]
mod settings_window_error_tests;
