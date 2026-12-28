//! The open album and its tracks under each rating system, and the menus that rate them.

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::BridgeAlbumRating;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::album as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use super::{open_album, open_album_menu};
use crate::{shot, Draw};

pub(crate) const SCENES: [Scene<Draw>; 6] = [
    shot("gpui.album.rating", stars),
    shot("gpui.album.rating.heart", heart),
    shot("gpui.album.rating.none", none),
    shot("gpui.album.track-menu.heart", track_menu_heart),
    shot("gpui.album.track-menu.none", track_menu_none),
    shot("gpui.album.track-menu.rate", track_menu_rate),
];

/// The open album rated as `rating`, with its page's menu open, after `act` did what the scene
/// shows in the menu.
fn open_rating_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    rating: BridgeAlbumRating,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, fixture::rated_as(rating), |hands| {
        open_album_menu(hands)?;
        act(hands)
    })
}

fn stars(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let rating = fixture::stars_of_two();
    open_rating_menu(renderer, name, board, rating, |hands| hands.press("Rate"))
}

fn heart(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let rating = fixture::hearts_of_two();
    open_rating_menu(renderer, name, board, rating, |hands| hands.hover("Remove heart"))
}

fn none(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_rating_menu(renderer, name, board, BridgeAlbumRating::Hidden, |_| Ok(()))
}

/// The menu of the first track's row on the open album of `host`, after `act` did what the
/// scene shows in it.
fn open_track_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, host, |hands| {
        // Where the boards' menu has its corner.
        hands.press_secondary_at(point(px(520.), px(676.)))?;
        act(hands)
    })
}

fn track_menu_heart(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let unhearted = BridgeAlbumRating::Heart { hearted: false, hearters: None };
    let host = fixture::rated_as(unhearted);
    open_track_menu(renderer, name, board, host, |hands| hands.hover("Remove heart"))
}

fn track_menu_none(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::rated_as(BridgeAlbumRating::Hidden);
    open_track_menu(renderer, name, board, host, |_| Ok(()))
}

fn track_menu_rate(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::rated_library();
    open_track_menu(renderer, name, board, host, |hands| hands.press("Rate"))
}
