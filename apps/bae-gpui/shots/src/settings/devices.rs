//! Your devices in the Settings window, with the sheet of Add device and the alerts about a
//! removed device's cut-off.

use std::rc::Rc;

use bae_gpui_app_host::{
    devices_window::{DevicesWindow, OpenDevices},
    FakeApp, SceneWindow,
};
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{
    BridgeAddDeviceEnd, BridgeAddDeviceRequest, BridgeAddDeviceStatus, BridgeCloudProvider,
    BridgeProviderSignOut,
};
use bae_gpui_bae_kit_services::{DeviceCutOffRefusal, DeviceCutOffStep, LibrarySessionHandle};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_fixtures::settings::devices as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{system, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 9] = [
    shot("gpui.settings.devices", devices),
    shot("gpui.settings.devices.cut-off", cut_off),
    shot("gpui.settings.devices.cut-off-other", cut_off_other),
    shot("gpui.settings.devices.cut-off-running", cut_off_running),
    shot("gpui.settings.devices.cut-off-not-here", cut_off_not_here),
    shot("gpui.settings.add-device", add_device),
    shot("gpui.settings.add-device.request", request),
    shot("gpui.settings.add-device.added", added),
    shot("gpui.settings.add-device.ended", ended),
];

/// Draws Your devices of `library` after `act`.
fn page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneWindow<'_, DevicesWindow>, &OpenDevices) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    FakeApp::capture_devices(renderer, name, board, library, system(), act)
}

fn devices(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::library_with_removed_devices();
    page(renderer, name, board, library, |_, _| Ok(()))
}

/// The alert about `step` over the page.
fn asking(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    step: DeviceCutOffStep,
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::library(), |scene, _| {
        scene.change(|devices, window, cx| {
            let window = window.window_handle().window_id();
            devices
                .ui
                .update(cx, |ui, cx| ui.ask_about_cut_off(window, step, Rc::new(|_, _| ()), cx));
        })
    })
}

fn provider_step(offers_cut_off: bool) -> DeviceCutOffStep {
    DeviceCutOffStep::Provider {
        device: 2,
        instruction: BridgeProviderSignOut::RemoveAppAccess {
            provider: BridgeCloudProvider::Dropbox,
        },
        offers_cut_off,
    }
}

fn cut_off(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    asking(renderer, name, board, provider_step(true))
}

fn cut_off_other(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    asking(renderer, name, board, provider_step(false))
}

fn retry(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    reason: DeviceCutOffRefusal,
) -> gpui::Result<CapturedShot> {
    asking(renderer, name, board, DeviceCutOffStep::Retry { device: 2, reason })
}

fn cut_off_running(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    retry(renderer, name, board, DeviceCutOffRefusal::ProviderRequestRunning)
}

fn cut_off_not_here(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    retry(renderer, name, board, DeviceCutOffRefusal::DeviceNotGone)
}

/// The sheet of Add device after `then`.
fn sheet(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    then: impl FnOnce(&mut SceneWindow<'_, DevicesWindow>, &OpenDevices) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::library(), |scene, open| {
        scene.step(WindowStep::Click("Add device…"))?;
        then(scene, open)
    })
}

/// The sheet after its pairing reports `status`.
fn reporting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    status: BridgeAddDeviceStatus,
) -> gpui::Result<CapturedShot> {
    sheet(renderer, name, board, |scene, open| {
        open.handle.settings().personal.pairing.deliver(status);
        scene.settle()
    })
}

fn add_device(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    sheet(renderer, name, board, |_, _| Ok(()))
}

fn request(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let request = BridgeAddDeviceRequest::for_test("Tablet", 412_778);
    let status = BridgeAddDeviceStatus::Waiting { request: Some(request) };
    reporting(renderer, name, board, status)
}

fn added(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    sheet(renderer, name, board, |scene, open| {
        open.library.set_members(Ok(fixture::people(&[(5, "Tablet")])));
        open.handle.settings().personal.pairing.deliver(BridgeAddDeviceStatus::Ended {
            end: BridgeAddDeviceEnd::Added { name: "Tablet".into() },
        });
        scene.settle()
    })
}

fn ended(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let status = BridgeAddDeviceStatus::Ended { end: BridgeAddDeviceEnd::Expired };
    reporting(renderer, name, board, status)
}
