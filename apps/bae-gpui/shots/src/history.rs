//! The side pane's history over the grid, as its boards show it.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::history as fixture;
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 4] = [
    shot("gpui.history.page", page),
    shot("gpui.history.page.empty", empty),
    shot("gpui.history.page.none-from-person", none_from_person),
    shot("gpui.history.page.track-menu", track_menu),
];

/// The side pane's history open over the grid of `library`, after `act` did what a person does
/// in it.
fn history(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library);
    MainWindowStage { host, open_album: None, active: true }.capture(
        renderer,
        name,
        board,
        |hands| {
            hands.press("Queue")?;
            hands.press("History")?;
            act(hands)
        },
    )
}

fn page(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    history(renderer, name, board, fixture::library(), |_| Ok(()))
}

fn empty(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    history(renderer, name, board, fixture::no_plays(), |_| Ok(()))
}

fn none_from_person(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    history(renderer, name, board, fixture::none_from_ben(), |hands| {
        hands.press("Everyone")?;
        // Ben's two plays name Ben above the menu's item.
        hands.press_nth("Ben", 2)
    })
}

fn track_menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    history(renderer, name, board, fixture::library(), |hands| {
        hands.press_secondary_at(point(px(920.), px(230.)))?;
        hands.hover("Go to album")
    })
}
