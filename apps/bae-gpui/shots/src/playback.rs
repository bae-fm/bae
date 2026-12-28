//! The now playing bar, casting and the queue over the grid, as their boards show them.

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::{BridgeAirPlayCode, BridgeAirPlayCodeRefused};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::{main_window::publish_position_at, playback as fixture};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 22] = [
    shot("gpui.playback.bar.nothing-played", nothing_played),
    shot("gpui.playback.bar.side-ended", side_ended),
    shot("gpui.playback.bar.side-ended-no-pause", side_ended_no_pause),
    shot("gpui.playback.bar.track-menu", track_menu),
    shot("gpui.playback.bar.waiting-on-cloud", waiting_on_cloud),
    shot("gpui.playback.cast-picker", cast_picker),
    shot("gpui.playback.cast-picker.owner-deciding", cast_picker_owner_deciding),
    shot("gpui.playback.cast-pin", cast_pin),
    shot("gpui.playback.cast-pin.pairing", cast_pin_pairing),
    shot("gpui.playback.cast-pin.pairing-lost", cast_pin_pairing_lost),
    shot("gpui.playback.cast-pin.password", cast_pin_password),
    shot("gpui.playback.cast-pin.refused", cast_pin_refused),
    shot("gpui.playback.cast-pin.wrong-code", cast_pin_wrong_code),
    shot("gpui.playback.casting", casting),
    shot("gpui.playback.casting.no-volume", casting_no_volume),
    shot("gpui.playback.queue", queue),
    shot("gpui.playback.queue.nothing-up-next", nothing_up_next),
    shot("gpui.playback.queue.now-playing-menu", now_playing_menu),
    shot("gpui.playback.queue.tail-failed", tail_failed),
    shot("gpui.playback.queue.these-tracks", these_tracks),
    shot("gpui.playback.queue.track-menu", queue_track_menu),
    shot("gpui.playback.queue.track-removed", track_removed),
];

/// The grid over `library`, after `act` did what a person does in it.
fn grid(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library);
    MainWindowStage { host, open_album: None, active: true }.capture(renderer, name, board, act)
}

fn nothing_played(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::nothing_played(), |_| Ok(()))
}

fn side_ended(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::side_ended(true), |_| Ok(()))
}

fn side_ended_no_pause(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::side_ended(false), |hands| {
        hands.press("Pause between sides")
    })
}

fn track_menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::library(), |hands| {
        hands.press_secondary_at(point(px(90.), px(714.5)))?;
        hands.hover("Go to album")
    })
}

fn waiting_on_cloud(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::waiting_on_cloud(), |hands| {
        publish_position_at(hands.host, 5_000);
        hands.settle()
    })
}

fn cast_picker(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::casting(true), |hands| hands.press("Play on…"))
}

fn cast_picker_owner_deciding(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let mut library = fixture::casting(true);
    library.receiver_owner_decides = true;
    grid(renderer, name, board, library, |hands| {
        hands.host.line.hold("receiver_decision");
        hands.press("Play on…")?;
        hands.press("Kitchen")
    })
}

/// The grid over `library` after the person chose Kitchen in the Play on popover, and then did
/// `act`.
fn cast_to_kitchen(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, library, |hands| {
        hands.press("Play on…")?;
        hands.press("Kitchen")?;
        act(hands)
    })
}

/// A library whose Kitchen asks for its PIN, and refuses the first one for `refuses_first`.
fn asking_pin(refuses_first: Option<BridgeAirPlayCodeRefused>) -> FakeLibrary {
    fixture::kitchen_asks(BridgeAirPlayCode::Pin, "4821", refuses_first)
}

fn cast_pin(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    cast_to_kitchen(renderer, name, board, asking_pin(None), |hands| hands.type_text("48"))
}

fn cast_pin_pairing(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    cast_to_kitchen(renderer, name, board, asking_pin(None), |hands| {
        // The receiver takes the code and has not answered the cast yet.
        hands.host.line.hold("cast_answer");
        hands.type_text("4821")?;
        hands.press("Pair")
    })
}

fn cast_pin_wrong_code(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let library = asking_pin(Some(BridgeAirPlayCodeRefused::WrongCode));
    cast_to_kitchen(renderer, name, board, library, |hands| {
        hands.type_text("4821")?;
        hands.press("Pair")
    })
}

fn cast_pin_password(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let library = fixture::kitchen_asks(BridgeAirPlayCode::Password, "gardenwall", None);
    cast_to_kitchen(renderer, name, board, library, |hands| hands.type_text("gardenwall"))
}

fn cast_pin_refused(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    cast_to_kitchen(renderer, name, board, fixture::kitchen_locked_out(), |_| Ok(()))
}

fn cast_pin_pairing_lost(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::library(), |hands| {
        hands.host.libraries[0].publish_playback_failure(Some(fixture::pairing_lost()));
        hands.settle()
    })
}

fn casting(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::casting(true), |_| Ok(()))
}

fn casting_no_volume(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::casting(false), |_| Ok(()))
}

/// The side pane's queue open over the grid of `library`, after `act` did what a person does in
/// it.
fn open_queue(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, library, |hands| {
        hands.press("Queue")?;
        act(hands)
    })
}

fn queue(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::queue(), |hands| hands.hover("Night Ferry"))
}

fn nothing_up_next(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::nothing_up_next(), |_| Ok(()))
}

/// The queue with the menu of what is at `at` open, *Go to album* under the pointer.
fn queue_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    at: gpui::Point<gpui::Pixels>,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::queue(), |hands| {
        hands.press_secondary_at(at)?;
        hands.hover("Go to album")
    })
}

fn now_playing_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    queue_menu(renderer, name, board, point(px(900.), px(150.)))
}

fn queue_track_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    queue_menu(renderer, name, board, point(px(900.), px(300.)))
}

fn tail_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::tail_failed(), |_| Ok(()))
}

fn these_tracks(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::these_tracks(), |_| Ok(()))
}

fn track_removed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::track_removed(), |_| Ok(()))
}
