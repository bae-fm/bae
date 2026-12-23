//! The Settings window on its Appearance pane, with each status its sidebar
//! flags the Library pane with.

use bae_gpui_bae_kit::{BridgeSyncStatusWord, BridgeSyncTone};
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.settings.appearance", appearance),
    shot("gpui.settings.window.library-offline", library_offline),
    shot("gpui.settings.window.sync-problem", sync_problem),
];

fn appearance(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::library(), &[])
}

fn library_offline(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host =
        fixture::appearance::sync_state(BridgeSyncStatusWord::Offline, BridgeSyncTone::Warning);
    window(renderer, name, board, host, &[])
}

fn sync_problem(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host =
        fixture::appearance::sync_state(BridgeSyncStatusWord::StorageFull, BridgeSyncTone::Danger);
    window(renderer, name, board, host, &[])
}
