//! The Settings window on People and devices, over a fake library.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;

use crate::FakeApp;

/// The app with the fake core's library open and its Settings window over it, on People and
/// devices.
pub(super) struct SettingsPeople {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    /// This computer's preferences.
    _preferences: tempfile::TempDir,
}

impl SettingsPeople {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    pub(super) async fn open(library: FakeLibrary) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
        app.settle().expect("the library opens");
        let preferences = tempfile::tempdir().expect("make the preferences folder");
        let window = app.open_settings(preferences.path()).await;
        let mut people = Self { app, window, _preferences: preferences };
        people.window.click("settings-pane-1");
        people.settle();
        people.window.click("library-people");
        people.settle();
        people
    }

    /// Sends `input` to the window and holds its work to `budget`.
    pub(super) fn interaction(
        &mut self,
        budget: WorkBudget,
        input: impl FnOnce(&mut HarnessWindow),
    ) {
        let window = &mut self.window;
        self.app.counted(budget, |_| input(window));
    }

    pub(super) fn settle(&self) {
        self.app.settle().expect("the window settles");
    }

    /// The arguments of each call named `name` that the fake core has taken.
    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        let calls = self.app.host.line.calls();
        calls.iter().filter(|call| call.name == name).map(|call| call.arguments.clone()).collect()
    }

    pub(super) fn texts(&mut self) -> Vec<String> {
        self.window.painted_texts().into_iter().map(|(text, _)| text).collect()
    }

    /// Closes the Settings window and ends the test.
    pub(super) fn finish(mut self) {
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
