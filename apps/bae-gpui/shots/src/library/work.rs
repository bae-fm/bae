//! The page of a work, opened from the search, and the menu of one of its recordings.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fixtures::library::work as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{search::search, shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 2] =
    [shot("gpui.library.work", work), shot("gpui.library.work.track-menu", track_menu)];

/// The work's page over the albums view, after `act`.
fn page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let (library, found) = (fixture::library(), fixture::found());
    search(renderer, name, board, library, "low tide suite", found, |hands| {
        hands.press(fixture::TITLE)?;
        act(hands)
    })
}

fn work(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, |_| Ok(()))
}

fn track_menu(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, |hands| {
        // The board opens the menu over a recording, at this point of the window.
        hands.press_secondary_at(point(px(700.), px(630.)))?;
        hands.hover("Go to album")
    })
}
