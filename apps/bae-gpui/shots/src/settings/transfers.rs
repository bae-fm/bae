//! The Settings window on its Transfers pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 2] = [
    shot("gpui.settings.transfers", transfers),
    shot("gpui.settings.transfers.uploads-paused", uploads_paused),
];

const OPEN: [WindowStep; 1] = [WindowStep::Click("Transfers")];

fn transfers(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::library(), &OPEN)
}

fn uploads_paused(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::transfers::uploads_paused(), &OPEN)
}
