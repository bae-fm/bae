//! The Settings window on People and devices, over a fake library.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui::RootView;
use bae_gpui_app_host::pictures::png;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgePictureFit};
use bae_gpui_bae_kit_services::ImageContent;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeMemberSettings};
use bae_gpui_fixtures::settings::people;
use bae_gpui_services::file_panels::FilePanelResult;
use bae_gpui_settings_window::{ChoosePicture, PictureAnswer};
use bae_gpui_work_budgets::WorkBudget;

use crate::FakeApp;

/// Ben's row on People and devices.
pub(super) const BEN_ROW: &str = "person-4a1f2c3d-0000-4000-8000-000000000002";

pub(super) fn refusal() -> BridgeError {
    BridgeError::Diagnostic { category: BridgeErrorCategory::Config, detail: "Test refusal".into() }
}

/// What the app says of [`refusal`].
pub(super) const REFUSAL_LINE: &str = "Something went wrong with your settings.";

/// The household's library, which answers the picture that Ana, who has none, then picks.
pub(super) fn library_taking_a_picture() -> FakeLibrary {
    let library = people::library();
    let picture = ImageContent::Avatar { member: "member-1".into(), version: "avatar-next".into() };
    library.images.answer_image(&picture, 28, BridgePictureFit::Cover, Ok(Some(png())));
    library
}

/// The app with the fake core's library open and its Settings window over it, on People and
/// devices.
pub(super) struct SettingsPeople {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    /// The image picker of a window from [`Self::open`], none in the app's own window.
    picker: Option<TestPicker>,
}

/// An image picker that the test answers, for a window over the test's own preferences.
struct TestPicker {
    /// The answer that the open picker waits for, none while no picker is open.
    answer: Rc<RefCell<Option<PictureAnswer>>>,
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
        let answer = Rc::new(RefCell::new(None));
        let asked = answer.clone();
        let choose_picture: ChoosePicture = Rc::new(move |answer, _| {
            asked.replace(Some(answer));
            Some(Ok(()))
        });
        let window = app.open_settings_choosing(preferences.path(), choose_picture).await;
        let picker = TestPicker { answer, _preferences: preferences };
        Self { app, window, picker: Some(picker) }.on_people()
    }

    /// People and devices on the computer `host`, in the app's own Settings window, which
    /// follows the open library and asks the system's picker for a picture.
    pub(super) async fn open_following(host: FakeBridgeHost) -> Self {
        let mut app = FakeApp::open(host).await;
        app.settle().expect("the library opens");
        let window = app.open_companion(RootView::show_settings);
        Self { app, window, picker: None }.on_people()
    }

    /// Shows People and devices.
    fn on_people(mut self) -> Self {
        self.window.click("settings-pane-1");
        self.settle();
        self.window.click("library-people");
        self.settle();
        self
    }

    /// [`Self::open`] with Ben's page open.
    pub(super) async fn open_ben(library: FakeLibrary) -> Self {
        let mut people = Self::open(library).await;
        people.window.click(BEN_ROW);
        people.settle();
        people
    }

    /// The answer that the test's picker waits for.
    fn picker_answer(&self) -> &RefCell<Option<PictureAnswer>> {
        &self.picker.as_ref().expect("the window asks the test's picker").answer
    }

    /// Whether *Choose…* has a picker open that no test has answered.
    pub(super) fn picker_is_open(&self) -> bool {
        self.picker_answer().borrow().is_some()
    }

    /// Answers the open picker as the system's does, without waiting for what follows.
    pub(super) fn answer_picker(&mut self, picked: FilePanelResult<Vec<u8>>) {
        let answer = self.picker_answer().borrow_mut().take().expect("a picker is open");
        self.window.visual.update(|window, cx| answer(picked, window, cx));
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

    /// Hands on each answer that the fake core owes and no test holds.
    pub(super) fn hand_on_answers(&self) {
        while self.app.host.line.hand_on_next() {
            self.app.cx.run_until_parked();
        }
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
