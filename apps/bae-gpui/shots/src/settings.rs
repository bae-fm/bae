//! The Settings window's scenes, with one file for each pane's.

mod about;
mod appearance;
mod automation;
mod devices;
mod import;
mod library;
mod people;
mod playback;
mod save_as;
mod storage;
mod subsonic;
mod sync;
mod sync_setup;
mod transfers;

use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::appearance_preferences::{GpuiAppearance, GpuiAppearanceMode};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};

use super::Draw;

pub(super) const SCENES: &[&[Scene<Draw>]] = &[
    &about::SCENES,
    &appearance::SCENES,
    &automation::SCENES,
    &devices::SCENES,
    &import::SCENES,
    &library::SCENES,
    &people::SCENES,
    &playback::SCENES,
    &save_as::SCENES,
    &storage::SCENES,
    &subsonic::SCENES,
    &sync::SCENES,
    &sync_setup::SCENES,
    &transfers::SCENES,
];

/// The Settings window over `host`'s library after `steps`, on a computer that
/// follows the system's theme.
fn window(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    FakeApp::capture_settings(renderer, name, board, host, system(), steps)
}

/// The appearance of a computer that follows the system's theme.
fn system() -> GpuiAppearance {
    GpuiAppearance { mode: GpuiAppearanceMode::System, ..BaeShotLook::SCREEN.preferences() }
}
