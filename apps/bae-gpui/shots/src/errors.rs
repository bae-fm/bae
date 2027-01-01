//! The window's error alert, over the library.

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::{BridgeOriginalProblem, BridgePlaybackErrorReason};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::{errors as fixture, main_window::ALBUM, settings::kept_library::COMPUTER};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 5] = [
    shot("gpui.errors.alert", alert),
    shot("gpui.errors.alert.own-titles", own_titles),
    shot("gpui.errors.alert.play-no-answer", |renderer, name, board| {
        let reason = BridgePlaybackErrorReason::ComputerNotReached { computer: COMPUTER.into() };
        playback_failed(renderer, name, board, reason)
    }),
    shot("gpui.errors.alert.play-original-missing", |renderer, name, board| {
        let reason = BridgePlaybackErrorReason::OriginalUnavailable {
            track: "Harbor Lights".into(),
            computer: COMPUTER.into(),
            problem: BridgeOriginalProblem::Missing,
        };
        playback_failed(renderer, name, board, reason)
    }),
    shot("gpui.errors.alert.play-outcome", play_outcome),
];

/// The call that pins a release, which the scene holds until the album's page is closed.
const PIN: &str = "queue_pin_releases";

/// The window over `library` after `act` had core fail a command.
fn over(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library);
    let stage = MainWindowStage { host, open_album: None, active: true };
    stage.capture(renderer, name, board, act)
}

/// The window over a library whose playback stopped for `reason`.
fn playback_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    reason: BridgePlaybackErrorReason,
) -> gpui::Result<CapturedShot> {
    over(renderer, name, board, fixture::grid(), |hands| {
        hands.host.libraries[0].publish_playback_failure(Some(reason));
        hands.settle()
    })
}

/// Chooses *Shuffle library* in the menu bar.
fn shuffle_library(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    hands.press("Playback")?;
    hands.press("Shuffle library")
}

fn alert(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    over(r, name, board, fixture::play_fails(), shuffle_library)
}

fn play_outcome(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    over(r, name, board, fixture::nothing_to_play(), shuffle_library)
}

/// A pin that fails after its album's page closed, which titles the alert with what failed.
fn own_titles(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    over(r, name, board, fixture::pin_fails(), |hands| {
        hands.press(ALBUM)?;
        // The page's button, which paints after those of the five cards the grid shows.
        hands.press_nth("Album options", 5)?;
        hands.press("Manage storage…")?;
        hands.host.line.hold(PIN);
        hands.press("Pin")?;
        hands.press("Done")?;
        hands.press(ALBUM)?;
        hands.host.line.release(PIN);
        hands.settle()
    })
}
