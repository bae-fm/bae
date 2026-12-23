//! The Settings window on its Library pane.

use bae_gpui_app_host::SettingsStep;
use bae_gpui_bae_kit::BridgeAdminChangeState;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::library as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 8] = [
    shot("gpui.settings.library", admin),
    shot("gpui.settings.library.member", member),
    shot("gpui.settings.library.not-synced", not_synced),
    shot("gpui.settings.library.sync-problem", sync_problem),
    shot("gpui.settings.library.rename", rename),
    shot("gpui.settings.library.rename-waiting", rename_waiting),
    shot("gpui.settings.library.rename-done", rename_done),
    shot("gpui.settings.library.renamed", renamed),
];

/// Chooses the Library pane in the list.
const LIBRARY: SettingsStep = SettingsStep::Click("Library");

fn pane(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, host, &[LIBRARY])
}

fn admin(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::admin())
}

fn member(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::member())
}

fn not_synced(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::not_synced())
}

fn sync_problem(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::sync_problem())
}

fn rename(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let steps = [
        LIBRARY,
        SettingsStep::Click("Rename…"),
        SettingsStep::Type("Our music"),
        SettingsStep::Key("ctrl-a"),
    ];
    window(renderer, name, board, fixture::admin(), &steps)
}

fn rename_waiting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::renaming("Home music", BridgeAdminChangeState::Waiting);
    pane(renderer, name, board, host)
}

fn rename_done(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::renaming("Our music", BridgeAdminChangeState::Done);
    pane(renderer, name, board, host)
}

fn renamed(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::renamed())
}
