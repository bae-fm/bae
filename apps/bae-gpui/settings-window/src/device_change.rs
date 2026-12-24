//! Removing a device and confirming that it was cut off, which both go on after the page that
//! asked closes: the app's alert then asks about the step they leave, or says why they failed.

use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::{strings::Strings, text, BridgeError};
use bae_gpui_bae_kit_services::{
    confirm_device_cut_off_leaving_step, remove_device_leaving_step, DeviceCutOffStep, Library,
    LibraryCalls, LibrarySessionHandle,
};
use gpui::{App, Window, WindowId};

use crate::{page_change::PageChange, settings_devices::GpuiSettingsDevices};

/// What a removal or a confirmation that a list of devices asks for is started with. The app's
/// alert keeps it until the person answers about the step, which may be after the page and its
/// library have closed.
pub(crate) struct DeviceChange<H: LibrarySessionHandle> {
    change: PageChange<GpuiSettingsDevices<H>>,
    library: Rc<Library<H>>,
}

impl<H: LibrarySessionHandle> Clone for DeviceChange<H> {
    fn clone(&self) -> Self {
        Self { change: self.change.clone(), library: self.library.clone() }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls> DeviceChange<H> {
    /// The changes that `change`'s list asks for to the devices of `library`.
    pub(crate) fn new(change: PageChange<GpuiSettingsDevices<H>>, library: Rc<Library<H>>) -> Self {
        Self { change, library }
    }

    /// Removes `device`, which the person asked for in the window `window`.
    pub(crate) fn remove(mut self, device: u64, window: WindowId, cx: &mut App) {
        self.change.window = window;
        let call = remove_device_leaving_step(self.library.sync(), device);
        self.run(removal_failed, call, cx);
    }

    /// Tells the library that the person cut a removed device off at the provider.
    fn confirm(mut self, device: u64, window: WindowId, cx: &mut App) {
        self.change.window = window;
        let call = confirm_device_cut_off_leaving_step(self.library.sync(), device);
        self.run(confirmation_failed, call, cx);
    }

    fn run(
        self,
        title: fn(&Strings) -> String,
        call: impl Future<Output = Result<Option<DeviceCutOffStep>, BridgeError>> + 'static,
        cx: &mut App,
    ) {
        let change = self.change.clone();
        let done = move |step: Option<DeviceCutOffStep>, cx: &mut App| {
            if let Some(step) = step {
                self.ask(step, cx);
            }
        };
        change.run("Change the library's devices", title, call, done, cx);
    }

    /// Asks about `step` in the app's alert, which shows whichever page the person is on by then.
    fn ask(self, step: DeviceCutOffStep, cx: &mut App) {
        let device = match &step {
            DeviceCutOffStep::Provider { device, .. } | DeviceCutOffStep::Retry { device, .. } => {
                *device
            }
        };
        let (ui, window) = (self.change.ui.clone(), self.change.window);
        let confirm = Rc::new(move |window: &mut Window, cx: &mut App| {
            self.clone().confirm(device, window.window_handle().window_id(), cx);
        });
        ui.update(cx, |ui, cx| ui.ask_about_cut_off(window, step, confirm, cx));
    }
}

pub(crate) fn removal_failed(strings: &Strings) -> String {
    text!(strings, Localizable, "Removal failed").into_owned()
}

fn confirmation_failed(strings: &Strings) -> String {
    text!(strings, Localizable, "Confirmation failed").into_owned()
}
