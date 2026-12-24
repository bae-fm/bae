use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeDropboxLocation, BridgeError, BridgeStorageFolder,
    BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::StorageFolderBrowser;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::{FakeBridgeHost, FakeSync};
use bae_gpui_services::cloud_sync_setup::CloudSyncSetup;
use bae_gpui_settings_window::GpuiFolderPicker;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity};

use super::hosted::Hosted;
use crate::{layer_window::LayerWindow, FakeApp};

pub(super) fn dropbox(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: name.into() },
            account_label: None,
            folder_label: None,
        },
    }
}

pub(super) fn one_drive(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::OneDrive {
            drive_id: "drive".into(),
            folder_id: name.into(),
            account_label: None,
            folder_label: None,
        },
    }
}

/// The picker over its window, signed in and showing the provider's first folders.
pub(super) struct FolderPickerWindow {
    pub window: LayerWindow<Hosted<GpuiFolderPicker>>,
    pub fake: Arc<FakeSync>,
    pub browser: Entity<StorageFolderBrowser>,
}

impl FolderPickerWindow {
    pub(super) async fn open_dropbox(folders: Vec<BridgeStorageFolder>) -> Self {
        Self::open(BridgeCloudProvider::Dropbox, |fake| {
            fake.replies.lock().unwrap().dropbox_folders.set((), vec![Ok(folders)]);
        })
        .await
    }

    /// Dropbox's picker, whose first list fails.
    pub(super) async fn open_dropbox_failing(error: BridgeError) -> Self {
        Self::open(BridgeCloudProvider::Dropbox, |fake| {
            fake.replies.lock().unwrap().dropbox_folders.set((), vec![Err(error)]);
        })
        .await
    }

    /// OneDrive's picker, in the drive's top folder.
    pub(super) async fn open_one_drive(folders: Vec<BridgeStorageFolder>) -> Self {
        Self::open(BridgeCloudProvider::OneDrive, |fake| {
            let root = one_drive("OneDrive");
            let mut replies = fake.replies.lock().unwrap();
            replies.onedrive_folders.set(root.location.clone(), vec![Ok(folders)]);
            replies.onedrive_root.set((), vec![Ok(root)]);
        })
        .await
    }

    async fn open(provider: BridgeCloudProvider, answers: impl FnOnce(&FakeSync)) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let fake = Arc::new(FakeSync::open(&app.host.line));
        fake.replies.lock().unwrap().sign_in.set(provider.clone(), vec![Ok(())]);
        answers(&fake);
        let count = UnansweredCount::default();
        let unanswered = count.clone();
        app.also_await(move |_| unanswered.value());
        let browser = fake.clone().folder_browser(provider, count).unwrap();
        let browser = app.cx.update(|cx| cx.new(|_| browser));
        let shown = browser.clone();
        let window = LayerWindow::open_in(app, "en-US", move |parts, window, cx| {
            Hosted::new(parts, window, cx, |parts, window, cx| {
                GpuiFolderPicker::new(
                    shown,
                    parts.stack.clone(),
                    parts.theme.clone(),
                    parts.strings.clone(),
                    window,
                    cx,
                )
            })
        })
        .await;
        let mut picker = Self { window, fake, browser };
        picker.change(|browser, cx| browser.sign_in(cx));
        picker
    }

    /// Do what the sheet around the picker does with the browser, outside any budget.
    pub(super) fn change(
        &mut self,
        change: impl FnOnce(&mut StorageFolderBrowser, &mut gpui::Context<StorageFolderBrowser>),
    ) {
        let browser = self.browser.clone();
        let app = &mut self.window.component.app;
        app.cx.update(|cx| browser.update(cx, change));
        app.settle().unwrap();
    }

    /// The person leaves the call the browser has out, whose answer the fake holds.
    pub(super) fn leave(&mut self) {
        let browser = self.browser.clone();
        let app = &mut self.window.component.app;
        app.cx.update(|cx| browser.update(cx, |browser, cx| browser.cancel(cx)));
    }

    pub(super) fn click(&mut self, name: &'static str, id: &'static str) {
        self.window.component.input(name, |window| window.click(id));
    }

    /// Press what starts a provider call, whose answer draws once more.
    pub(super) fn click_for_answer(&mut self, name: &'static str, id: &'static str) {
        let budget = WorkBudget::discrete(name).allow_draws(3, "the provider's answer draws once");
        self.window.component.counted(budget, |window| window.click(id));
    }

    pub(super) fn start_naming(&mut self) {
        self.window.component.update("Press New folder", |hosted, window, cx| {
            hosted.view.update(cx, |picker, cx| picker.start_naming(window, cx));
        });
    }

    pub(super) fn is_naming(&mut self) -> bool {
        let view = self.window.view.clone();
        self.window.component.app.cx.read(|cx| view.read(cx).view.read(cx).is_naming())
    }

    pub(super) fn path(&mut self) -> Vec<String> {
        let browser = self.browser.clone();
        self.window.component.app.cx.read(|cx| {
            let listing = browser.read(cx).listing().expect("the folders were read");
            listing.path.iter().map(|folder| folder.name.clone()).collect()
        })
    }

    pub(super) fn chosen(&mut self) -> Option<String> {
        self.chosen_folder().map(|folder| folder.name)
    }

    pub(super) fn chosen_folder(&mut self) -> Option<BridgeStorageFolder> {
        let browser = self.browser.clone();
        self.window.component.app.cx.read(|cx| browser.read(cx).selected().cloned())
    }

    pub(super) fn words(&mut self) -> Vec<String> {
        self.window.component.input.painted_words()
    }

    /// Each time the window paints `words`, from the top, whether it paints them as selected.
    pub(super) fn marks(&mut self, words: &str) -> Vec<bool> {
        let painted = self.window.component.input.painted_semantics().into_iter();
        painted
            .filter(|(said, _)| said.role == Role::Text && said.label.as_deref() == Some(words))
            .map(|(said, _)| said.selected == Some(true))
            .collect()
    }

    pub(super) fn finish(self) {
        let Self { window, fake, browser } = self;
        let LayerWindow { view, mut component } = window;
        component.input.visual.update(|window, _| window.remove_window());
        // The fake's reads end once nothing holds it.
        drop((view, browser, fake));
        component.app.cx.update(|_| {});
        component.app.finish();
    }
}
