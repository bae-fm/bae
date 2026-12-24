//! The now playing bar, casting and the queue over the grid, as their boards show them.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::{main_window::publish_position_at, playback as fixture};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 14] = [
    shot("gpui.playback.bar.nothing-played", nothing_played),
    shot("gpui.playback.bar.side-ended", side_ended),
    shot("gpui.playback.bar.side-ended-no-pause", side_ended_no_pause),
    shot("gpui.playback.bar.track-menu", track_menu),
    shot("gpui.playback.bar.waiting-on-cloud", waiting_on_cloud),
    shot("gpui.playback.cast-picker", cast_picker),
    shot("gpui.playback.casting", casting),
    shot("gpui.playback.casting.no-volume", casting_no_volume),
    shot("gpui.playback.queue", queue),
    shot("gpui.playback.queue.nothing-up-next", nothing_up_next),
    shot("gpui.playback.queue.now-playing-menu", now_playing_menu),
    shot("gpui.playback.queue.tail-failed", tail_failed),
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
    MainWindowStage { host, open_album: None }.capture(renderer, name, board, act)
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
        hands.press_secondary_at(point(px(90.), px(720.)))?;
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
    grid(renderer, name, board, fixture::casting(true), |hands| {
        hands.press("Playing on Living Room")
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
    queue_menu(renderer, name, board, point(px(900.), px(262.)))
}

fn tail_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::tail_failed(), |_| Ok(()))
}

fn track_removed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_queue(renderer, name, board, fixture::track_removed(), |_| Ok(()))
}
