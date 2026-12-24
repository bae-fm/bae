//! The Settings window on its About pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 1] = [shot("gpui.settings.about", about)];

fn about(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::library(), &[WindowStep::Click("About")])
}
