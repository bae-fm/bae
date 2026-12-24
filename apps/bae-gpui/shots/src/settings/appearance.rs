//! The Settings window on its Appearance pane, with each status its sidebar
//! flags the Library pane with.

use std::sync::Arc;

use bae_gpui_app_host::{settings_directory, FakeApp};
use bae_gpui_bae_kit::{appearance_preferences::GpuiAppearancePreferences, BridgeSyncTone};
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{system, window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 4] = [
    shot("gpui.settings.appearance", appearance),
    shot("gpui.settings.appearance.unread", unread),
    shot("gpui.settings.window.library-offline", library_offline),
    shot("gpui.settings.window.sync-problem", sync_problem),
];

fn appearance(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::library(), &[])
}

/// The pane over a saved appearance that bae can't read.
#[expect(
    clippy::disallowed_methods,
    reason = "the scene writes a bad file over its own temporary preference"
)]
fn unread(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let preferences = settings_directory();
    std::fs::write(preferences.path().join("appearance.json"), "not JSON")?;
    let host = Arc::new(fixture::library());
    FakeApp::capture_settings_after(renderer, name, board, host, system(), |scene| {
        scene.change(|_, _, cx| {
            cx.set_global(GpuiAppearancePreferences::open(preferences.path()));
        })
    })
}

fn library_offline(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::appearance::sync_state("core.sync.offline", BridgeSyncTone::Warning);
    window(renderer, name, board, host, &[])
}

fn sync_problem(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host =
        fixture::appearance::sync_state("core.sync.status.storage_full", BridgeSyncTone::Danger);
    window(renderer, name, board, host, &[])
}
