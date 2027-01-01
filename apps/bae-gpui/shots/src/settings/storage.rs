//! The Settings window on its Storage pane.

use std::sync::Arc;

use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fixtures::settings as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{system, window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 5] = [
    shot("gpui.settings.storage", storage),
    shot("gpui.settings.storage.kept-here", |renderer, name, board| {
        window(renderer, name, board, fixture::storage::kept_here(), &[OPEN])
    }),
    shot("gpui.settings.storage.from-before-reset", from_before_reset),
    shot("gpui.settings.storage.delete-from-before-reset", delete_from_before_reset),
    shot("gpui.settings.storage.deleting-before-reset", deleting_before_reset),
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

fn deleting_before_reset(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = Arc::new(fixture::storage::deleting_before_reset());
    host.line.hold("delete_data_from_before_reset");
    let library = host.libraries[0].clone();
    FakeApp::capture_settings_after(renderer, name, board, host, system(), move |scene| {
        let confirm = [OPEN, WindowStep::Click("Delete…"), WindowStep::Press("Delete")];
        confirm.into_iter().try_for_each(|step| scene.step(step))?;
        // The measurement stops counting the old data as its deletion starts.
        library.publish_device_storage(Ok(fixture::storage::without_old_data()));
        scene.settle()
    })
}
