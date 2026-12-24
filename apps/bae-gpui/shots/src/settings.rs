//! The Settings window's scenes, with one file for each pane's.

mod appearance;
mod library;
mod playback;

use bae_gpui_app_host::{FakeApp, SettingsStep};
use bae_gpui_bae_kit::appearance_preferences::{GpuiAppearance, GpuiAppearanceMode};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};

use super::Draw;

pub(super) const SCENES: &[&[Scene<Draw>]] =
    &[&appearance::SCENES, &library::SCENES, &playback::SCENES];

/// The Settings window over `host`'s library after `steps`, on a computer that
/// follows the system's theme.
fn window(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    steps: &[SettingsStep],
) -> gpui::Result<CapturedShot> {
    let preferences =
        GpuiAppearance { mode: GpuiAppearanceMode::System, ..BaeShotLook::SCREEN.preferences() };
    FakeApp::capture_settings(renderer, name, board, host, preferences, steps)
}
