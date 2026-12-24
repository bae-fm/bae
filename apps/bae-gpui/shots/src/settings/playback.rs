//! The Settings window on its Playback pane.

use bae_gpui_app_host::SettingsStep;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::settings::playback as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 5] = [
    shot("gpui.settings.playback", this_computer),
    shot("gpui.settings.playback.receivers-looking", looking),
    shot("gpui.settings.playback.receivers-found", found),
    shot("gpui.settings.playback.receiver-menu", menu),
    shot("gpui.settings.playback.receiver-details", details),
];

/// Chooses the Playback pane in the list.
const PLAYBACK: SettingsStep = SettingsStep::Click("Playback");

/// Turns Restore on launch on, as the boards draw it.
const RESTORE: SettingsStep = SettingsStep::Click("Restore on launch");

/// Opens the menu of the first receiver.
const MORE: SettingsStep = SettingsStep::Click("More");

fn pane(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    then: &[SettingsStep],
) -> gpui::Result<CapturedShot> {
    let steps = [&[PLAYBACK, RESTORE], then].concat();
    window(renderer, name, board, FakeBridgeHost::with_library(library), &steps)
}

fn this_computer(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::this_computer(), &[])
}

fn looking(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::looking(), &[])
}

fn found(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::found(), &[])
}

fn menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::found(), &[MORE])
}

fn details(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    // The menu paints its items as text, so the keys choose its first one.
    let steps = [MORE, SettingsStep::Key("down"), SettingsStep::Key("enter")];
    pane(renderer, name, board, fixture::found(), &steps)
}
