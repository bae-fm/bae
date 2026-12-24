//! The Settings window on its Automation pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.settings.automation.off", off),
    shot("gpui.settings.automation.running", running),
    shot("gpui.settings.automation.start-failed", start_failed),
];

/// Chooses the Automation pane in the list.
const AUTOMATION: WindowStep = WindowStep::Click("Automation");

fn off(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::library(), &[AUTOMATION])
}

fn running(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let steps = [AUTOMATION, WindowStep::Click("Copy token")];
    window(renderer, name, board, fixture::automation::running(), &steps)
}

fn start_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::automation::start_failed(), &[AUTOMATION])
}
