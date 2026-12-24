//! Removing a device and confirming that it was cut off, which both go on after the page that
//! asked closes: the app's alert then asks about the step they leave, or says why they failed.

use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, diagnostics::error_failed_call, strings::Strings, text,
    BridgeError,
};
use bae_gpui_bae_kit_services::{
    confirm_device_cut_off_leaving_step, remove_device_leaving_step, DeviceCutOffStep, Library,
    LibraryCalls, LibrarySessionHandle,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::ui_store::{self, UiStore};
use gpui::{App, Entity, WeakEntity, Window, WindowId};

use crate::{settings_devices::GpuiSettingsDevices, settings_pane_parts::SettingsPaneParts};

/// What a removal or a confirmation that Your devices asks for is started with. The app's alert
/// keeps it until the person answers about the step, which may be after the page and its library
/// have closed.
pub(crate) struct DeviceChange<H: LibrarySessionHandle> {
    page: WeakEntity<GpuiSettingsDevices<H>>,
    library: Rc<Library<H>>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
}

impl<H: LibrarySessionHandle> Clone for DeviceChange<H> {
    fn clone(&self) -> Self {
        Self {
            page: self.page.clone(),
            library: self.library.clone(),
            ui: self.ui.clone(),
            strings: self.strings.clone(),
            unanswered: self.unanswered.clone(),
        }
    }
}

/// Which change a failure is of.
#[derive(Clone, Copy)]
enum Change {
    Removal,
    Confirmation,
}

impl<H: LibrarySessionHandle + LibraryCalls> DeviceChange<H> {
    /// The changes of `page` to the devices of `library`, in the window of `parts`.
    pub(crate) fn new(
        page: WeakEntity<GpuiSettingsDevices<H>>,
        library: Rc<Library<H>>,
        parts: &SettingsPaneParts,
    ) -> Self {
        Self {
            page,
            library,
            ui: parts.ui.clone(),
            strings: parts.strings.clone(),
            unanswered: parts.unanswered().clone(),
        }
    }

    pub(crate) fn remove(self, device: u64, window: WindowId, cx: &mut App) {
        let call = remove_device_leaving_step(self.library.sync(), device);
        self.run(Change::Removal, call, window, cx);
    }

    /// Tells the library that the person cut a removed device off at the provider.
    fn confirm(self, device: u64, window: WindowId, cx: &mut App) {
        let call = confirm_device_cut_off_leaving_step(self.library.sync(), device);
        self.run(Change::Confirmation, call, window, cx);
    }

    fn run(
        self,
        change: Change,
        call: impl Future<Output = Result<Option<DeviceCutOffStep>, BridgeError>> + 'static,
        window: WindowId,
        cx: &mut App,
    ) {
        // A page that has closed shows neither that the change runs nor how it failed.
        drop(self.page.update(cx, |page, cx| page.change_started(cx)));
        let mut command = self.unanswered.command();
        cx.spawn(async move |cx| {
            let answer = command.run(call).await;
            cx.update(|cx| self.answered(change, answer, window, cx));
            drop(command);
        })
        .detach();
    }

    fn answered(
        self,
        change: Change,
        answer: Result<Option<DeviceCutOffStep>, BridgeError>,
        window: WindowId,
        cx: &mut App,
    ) {
        match answer {
            Ok(step) => {
                drop(self.page.update(cx, |page, cx| page.change_ended(None, cx)));
                if let Some(step) = step {
                    self.ask(step, window, cx);
                }
            }
            Err(error) => {
                error_failed_call("Change the library's devices", &error);
                let failure = error.display_error(self.strings.read(cx));
                let shown = self.page.update(cx, |page, cx| page.change_ended(failure, cx)).is_ok();
                if !shown {
                    let strings = self.strings.read(cx);
                    let title = match change {
                        Change::Removal => text!(strings, Localizable, "Removal failed"),
                        Change::Confirmation => {
                            text!(strings, Localizable, "Confirmation failed")
                        }
                    };
                    let title = Some(title.into_owned());
                    ui_store::show_error(&self.ui, &self.strings, window, &error, title, cx);
                }
            }
        }
    }

    /// Asks about `step` in the app's alert, which shows whichever page the person is on by then.
    fn ask(self, step: DeviceCutOffStep, window: WindowId, cx: &mut App) {
        let device = match &step {
            DeviceCutOffStep::Provider { device, .. } | DeviceCutOffStep::Retry { device, .. } => {
                *device
            }
        };
        let ui = self.ui.clone();
        let confirm = Rc::new(move |window: &mut Window, cx: &mut App| {
            self.clone().confirm(device, window.window_handle().window_id(), cx);
        });
        ui.update(cx, |ui, cx| ui.ask_about_cut_off(window, step, confirm, cx));
    }
}
