//! The Settings window on its Subsonic pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::subsonic as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 8] = [
    shot("gpui.settings.subsonic.off", off),
    shot("gpui.settings.subsonic.running", running),
    shot("gpui.settings.subsonic.every-network", every_network),
    shot("gpui.settings.subsonic.network-menu", network_menu),
    shot("gpui.settings.subsonic.network-gone", network_gone),
    shot("gpui.settings.subsonic.no-sign-in", no_sign_in),
    shot("gpui.settings.subsonic.port-taken", port_taken),
    shot("gpui.settings.subsonic.start-failed", start_failed),
];

/// Chooses the Subsonic pane in the list.
const SUBSONIC: WindowStep = WindowStep::Click("Subsonic");

/// Opens the Available on menu.
const NETWORKS: WindowStep = WindowStep::Click("Available on");

fn pane(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, host, &[SUBSONIC])
}

fn off(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::off())
}

fn running(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::running())
}

fn every_network(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::every_network())
}

fn network_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::running(), &[SUBSONIC, NETWORKS])
}

fn network_gone(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, fixture::network_gone(), &[SUBSONIC, NETWORKS])
}

fn no_sign_in(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::no_sign_in())
}

fn port_taken(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::port_taken())
}

fn start_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    pane(renderer, name, board, fixture::start_failed())
}
