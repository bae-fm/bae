//! Your devices over the fake core.

use std::sync::Arc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeCloudProvider, BridgeDeviceRemoval, BridgeProviderSignOut};
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeMemberSettings};
use bae_gpui_fixtures::settings::devices::library;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, AppContext};

use crate::{
    devices_window::{DevicesLook, DevicesWindow, OpenDevices},
    stage::theme,
    test_strings::english,
    FakeApp,
};

/// The line of the tests' failed read of the people as the centred notice shows it, without the
/// last period that the filled box keeps.
const FAILED_READ: &str = "Could not reach the cloud. Check your connection";

/// Panics unless `window` shows the failed read of the people as the notice that fills the page
/// under `heading`: the line over *Details* and *Retry*, with about as much room above the notice
/// as below it.
fn expect_centered_failure(window: &mut HarnessWindow, heading: &str) {
    let texts = window.painted_texts();
    let bounds = |words: &str| {
        let text = texts.iter().find(|(text, _)| text == words);
        text.unwrap_or_else(|| panic!("{words} is not painted: {texts:?}")).1
    };
    let (heading, line) = (bounds(heading), bounds(FAILED_READ));
    let (details, retry) = (bounds("Details"), bounds("Retry"));
    assert!(details.top() >= line.bottom() && retry.top() >= line.bottom(), "{texts:?}");
    let height = window.visual.update(|window, _| window.viewport_size().height);
    let (above, below) = (line.top() - heading.bottom(), height - retry.bottom());
    assert!((above - below).abs() < px(50.), "{above:?} above, {below:?} below");
}

/// The Settings window on Your devices, over a fake library.
struct Page {
    app: FakeApp,
    window: HarnessWindow,
    open: OpenDevices,
}

impl Page {
    /// The page of a person with this computer and a phone.
    async fn open() -> Self {
        Self::open_on(library()).await
    }

    async fn open_on(library: FakeLibrary) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let open = OpenDevices::open(&app.host, library);
        let unanswered = UnansweredCount::default();
        let awaited = unanswered.clone();
        app.also_await(move |_| awaited.value());
        let session = Arc::clone(&open.handle);
        let look = DevicesLook { theme: theme(), strings: english() };
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), |window, cx| {
                cx.new(|cx| DevicesWindow::new(session, unanswered, look, window, cx))
            })
        });
        app.cx.run_until_parked();
        let root = opening.await.expect("the test window opened");
        let mut window = HarnessWindow::new(root.into(), &app.cx);
        window.set_viewport();
        app.settle().expect("the page reads");
        Self { app, window, open }
    }

    /// The people's fake, whose answers a test sets.
    fn members(&self) -> Arc<FakeMemberSettings> {
        self.open.handle.settings().members.clone()
    }

    /// Sends `input` to the window and holds its work to `budget`.
    fn interaction(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        let window = &mut self.window;
        self.app.counted(budget, |_| input(window));
    }

    fn settle(&self) {
        self.app.settle().expect("the window settles");
    }

    /// The arguments of each call named `name` that the fake core has taken.
    fn calls(&self, name: &str) -> Vec<String> {
        self.app.host.line.arguments(name)
    }

    fn texts(&mut self) -> Vec<String> {
        self.window.painted_texts().into_iter().map(|(text, _)| text).collect()
    }

    /// Starts the window's accessibility tree, as a screen reader does.
    fn read_aloud(&mut self) {
        self.window.activate_accessibility();
        self.settle();
    }

    /// Opens the alert about removing Phone, from its menu.
    fn ask_to_remove_phone(&mut self) {
        self.window.click("device-more-2");
        self.settle();
        self.window.click("menu-line-0");
        self.settle();
    }

    /// Closes the window, which ends a pairing whose sheet is open.
    fn close_window(&mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.cx.run_until_parked();
        self.settle();
    }

    /// Ends the test, after `close_window`.
    fn finish(self) {
        self.open.handle.close_library(None).expect("the library closes");
        self.app.finish();
    }
}

/// A removal that leaves the step at Dropbox, which the person's account can confirm.
fn leaving_a_step() -> BridgeDeviceRemoval {
    BridgeDeviceRemoval {
        instruction: Some(BridgeProviderSignOut::RemoveAppAccess {
            provider: BridgeCloudProvider::Dropbox,
        }),
        offers_cut_off: true,
    }
}

mod add_device_tests;

mod gpui_settings_people_tests;

mod kept_library_people_tests;

mod people_page_change_tests;

mod people_page_interaction_tests;

mod people_page_leaving_tests;

mod people_page_leaving_tests_changes;

mod settings_people;
