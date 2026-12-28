//! The Settings window on its Playback pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::settings::playback as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 6] = [
    shot("gpui.settings.playback", this_computer),
    shot("gpui.settings.playback.receivers-looking", looking),
    shot("gpui.settings.playback.receivers-found", found),
    shot("gpui.settings.playback.receivers-owner-deciding", owner_deciding),
    shot("gpui.settings.playback.receiver-menu", menu),
    shot("gpui.settings.playback.receiver-details", details),
];

/// Chooses the Playback pane in the list.
const PLAYBACK: WindowStep = WindowStep::Click("Playback");

/// Turns Restore on launch on, as the boards draw it.
const RESTORE: WindowStep = WindowStep::Click("Restore on launch");

/// Opens the menu of the first receiver.
const MORE: WindowStep = WindowStep::Click("More");

fn pane(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    then: &[WindowStep],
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

fn owner_deciding(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(fixture::owner_deciding());
    host.line.hold("receiver_decision");
    let steps = [PLAYBACK, RESTORE, WindowStep::Click("Kitchen")];
    window(renderer, name, board, host, &steps)
}

fn menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::found(), &[MORE])
}

fn details(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    // The menu paints its items as text, so the keys choose its first one.
    let steps = [MORE, WindowStep::Key("down"), WindowStep::Key("enter")];
    pane(renderer, name, board, fixture::found(), &steps)
}
