//! The open album's Details sheet and a track's Credits popover.

use bae_gpui_fixtures::album::details::{self, Credits};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use super::open_album;
use crate::{shot, Draw};

pub(crate) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.album.credits", sheet),
    shot("gpui.album.credits.none", sheet_without_credits),
    shot("gpui.album.track-credits", track_credits),
];

/// The Details sheet of the release of the open album, which has `credits` of its credits.
fn open_details(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    credits: Credits,
) -> gpui::Result<CapturedShot> {
    let host = details::library(credits);
    open_album(renderer, name, board, host, |hands| hands.press("Details"))
}

fn sheet(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_details(renderer, name, board, Credits::All)
}

fn sheet_without_credits(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_details(renderer, name, board, Credits::None)
}

/// The Credits of the fourth track, from its row's menu.
fn track_credits(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, details::library(Credits::All), |hands| {
        hands.press_secondary_at(point(px(520.), px(812.)))?;
        hands.press("Credits")
    })
}
