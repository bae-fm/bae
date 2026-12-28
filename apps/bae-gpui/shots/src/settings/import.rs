//! The Settings window on its Import pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 9] = [
    shot("gpui.settings.import", discogs_off),
    shot("gpui.settings.import.checking-key", checking_key),
    shot("gpui.settings.import.discogs-connected", connected),
    shot("gpui.settings.import.discogs-info", discogs_info),
    shot("gpui.settings.import.key-rejected", key_rejected),
    shot("gpui.settings.import.key-unvalidated", key_unvalidated),
    shot("gpui.settings.import.musicbrainz-info", music_brainz_info),
    shot("gpui.settings.import.no-key", no_key),
    shot("gpui.settings.import.turn-off-discogs", turn_off_discogs),
];

/// Chooses the Import pane in the list.
const IMPORT: WindowStep = WindowStep::Click("Import");

/// The steps that type a key into the field and press Save.
const SAVE_KEY: [WindowStep; 3] =
    [IMPORT, WindowStep::Type(fixture::SAVED_KEY), WindowStep::ClickAndLeave("Save")];

fn pane(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, host, &[IMPORT])
}

fn discogs_off(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::discogs_off())
}

fn checking_key(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::checking_key(), &SAVE_KEY)
}

fn connected(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::connected())
}

fn discogs_info(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [IMPORT, WindowStep::ClickAndLeave("About Discogs")];
    window(renderer, name, board, fixture::discogs_off(), &steps)
}

fn key_rejected(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::rejecting_key(), &SAVE_KEY)
}

fn key_unvalidated(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::unvalidated())
}

fn music_brainz_info(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [IMPORT, WindowStep::ClickAndLeave("About MusicBrainz")];
    window(renderer, name, board, fixture::discogs_off(), &steps)
}

fn no_key(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::no_key())
}

fn turn_off_discogs(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [IMPORT, WindowStep::ClickAndLeave("Search Discogs")];
    window(renderer, name, board, fixture::connected(), &steps)
}
