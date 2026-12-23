use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    BridgeSyncStatusWord, BridgeSyncTone,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.settings.appearance", appearance),
    shot("gpui.settings.window.library-offline", library_offline),
    shot("gpui.settings.window.sync-problem", sync_problem),
];

/// The Settings window over `host`'s library, on a computer that follows the
/// system's theme.
fn window(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
) -> gpui::Result<CapturedShot> {
    let preferences =
        GpuiAppearance { mode: GpuiAppearanceMode::System, ..BaeShotLook::SCREEN.preferences() };
    FakeApp::capture_settings(renderer, name, board, host, preferences)
}

fn appearance(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::library())
}

fn library_offline(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::sync_state(BridgeSyncStatusWord::Offline, BridgeSyncTone::Warning);
    window(renderer, name, board, host)
}

fn sync_problem(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::sync_state(BridgeSyncStatusWord::StorageFull, BridgeSyncTone::Danger);
    window(renderer, name, board, host)
}
