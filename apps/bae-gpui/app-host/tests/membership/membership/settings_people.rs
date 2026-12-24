//! The Settings window on People and devices, over a fake library.

use std::sync::Arc;

use bae_gpui_app_host::pictures::png;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_services::ImageContent;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeMemberSettings};
use bae_gpui_fixtures::settings::people;
use bae_gpui_work_budgets::WorkBudget;

use crate::FakeApp;

/// Ben's row on People and devices.
pub(super) const BEN_ROW: &str = "person-4a1f2c3d-0000-4000-8000-000000000002";

pub(super) fn refusal() -> BridgeError {
    BridgeError::Diagnostic { category: BridgeErrorCategory::Config, detail: "Test refusal".into() }
}

/// The household's library, where Ana has a picture.
pub(super) fn library_with_picture() -> FakeLibrary {
    let mut view = people::household();
    let profile = view.own.as_mut().and_then(|own| own.profile.as_mut());
    profile.expect("Ana has a profile").avatar_version = Some("picture-1".into());
    let library = people::library();
    library.set_members(Ok(view));
    let picture = ImageContent::Avatar { member: "member-1".into(), version: "picture-1".into() };
    library.images.answer_image(&picture, 28, Ok(Some(png())));
    library
}

/// The app with the fake core's library open and its Settings window over it, on People and
/// devices.
pub(super) struct SettingsPeople {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    /// This computer's preferences.
    _preferences: tempfile::TempDir,
}

impl SettingsPeople {
    pub(super) async fn open(library: FakeLibrary) -> Self {
        Self::open_on(FakeBridgeHost::with_library(library)).await
    }

    /// [`Self::open`] on the computer `host`.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    pub(super) async fn open_on(host: FakeBridgeHost) -> Self {
        let mut app = FakeApp::open(host).await;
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

    /// [`Self::open`] with Ben's page open.
    pub(super) async fn open_ben(library: FakeLibrary) -> Self {
        let mut people = Self::open(library).await;
        people.window.click(BEN_ROW);
        people.settle();
        people
    }

    /// The people's fake, whose answers a test sets.
    pub(super) fn members(&self) -> Arc<FakeMemberSettings> {
        self.app.host.opened_settings().members.clone()
    }

    /// Clicks the control `id` and waits for what it opens.
    pub(super) fn click(&mut self, id: &'static str) {
        self.window.click(id);
        self.settle();
    }

    /// Starts the window's accessibility tree, as a screen reader does.
    pub(super) fn read_aloud(&mut self) {
        self.window.activate_accessibility();
        self.settle();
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

    /// Closes the Settings window, which leaves the page it shows.
    pub(super) fn close_window(&mut self) {
        let main = self.app.root.window_id();
        for window in self.app.cx.windows() {
            if window.window_id() != main {
                let closed = window.update(&mut self.app.cx, |_, window, _| window.remove_window());
                closed.expect("the Settings window is open");
            }
        }
        self.app.cx.run_until_parked();
    }

    /// The app's own window, where an alert shows once Settings has closed.
    pub(super) fn main_window(&mut self) -> HarnessWindow {
        let mut main = HarnessWindow::new(self.app.root.into(), &self.app.cx);
        main.activate_accessibility();
        self.settle();
        main
    }

    /// Closes the Settings window and ends the test.
    pub(super) fn finish(mut self) {
        self.close_window();
        self.app.finish();
    }
}
