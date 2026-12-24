//! The Settings window on its Storage pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.settings.storage", storage),
    shot("gpui.settings.storage.from-before-reset", from_before_reset),
    shot("gpui.settings.storage.delete-from-before-reset", delete_from_before_reset),
];

const OPEN: WindowStep = WindowStep::Click("Storage");

fn storage(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::storage::measured(), &[OPEN])
}

fn from_before_reset(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::storage::from_before_reset(), &[OPEN])
}

fn delete_from_before_reset(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [OPEN, WindowStep::Click("Delete…")];
    window(renderer, name, board, fixture::storage::from_before_reset(), &steps)
}
