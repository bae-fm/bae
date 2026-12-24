//! The title bar's search, with what it finds under its field.

use std::time::Duration;

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::BridgeSearchResults;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::search as fixture;
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.search.results", results),
    shot("gpui.search.results.none", nothing_found),
    shot("gpui.search.track-menu", track_menu),
];

/// How long after the last key the app asks core for what the field says.
const TYPING_PAUSE: Duration = Duration::from_millis(300);

/// The window over `library` with `query` typed in the search field, which core answers with
/// `found`, after `act`.
pub(crate) fn search(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    query: &str,
    found: BridgeSearchResults,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library);
    let stage = MainWindowStage { host, open_album: None, active: true };
    stage.capture(renderer, name, board, |hands| {
        hands.press("Search")?;
        hands.type_and_pause(query, TYPING_PAUSE)?;
        hands.host.opened_library().search().answer(query, 1, found);
        hands.settle()?;
        act(hands)
    })
}

fn results(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    search(r, name, board, fixture::library(), "low tide", fixture::low_tide(), |_| Ok(()))
}

fn nothing_found(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let found = BridgeSearchResults::default();
    search(r, name, board, fixture::library(), "zzz", found, |_| Ok(()))
}

fn track_menu(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    search(r, name, board, fixture::library(), "low tide", fixture::low_tide(), |hands| {
        // The board opens the menu over the first track, at this point of the window.
        hands.press_secondary_at(point(px(684.), px(318.)))?;
        hands.hover("Go to album")
    })
}
