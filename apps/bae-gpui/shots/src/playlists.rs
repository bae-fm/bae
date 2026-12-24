//! The side pane's playlists over the grid, and adding a track to one, as their boards show
//! them.

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit_views::GpuiMenu;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::{album, main_window::ALBUM, playback as fixture};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 9] = [
    shot("gpui.playlists.add-to-playlist", add_to_playlist),
    shot("gpui.playlists.delete", delete),
    shot("gpui.playlists.edit", edit),
    shot("gpui.playlists.list", list),
    shot("gpui.playlists.menu", menu),
    shot("gpui.playlists.new-playlist", new_playlist),
    shot("gpui.playlists.new-playlist.everyone", new_playlist_everyone),
    shot("gpui.playlists.playlist", playlist),
    shot("gpui.playlists.track-menu", track_menu),
];

/// The side pane's playlists open over the grid, after `act` did what a person does in it.
fn playlists(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(fixture::library());
    MainWindowStage { host, open_album: None, active: true }.capture(
        renderer,
        name,
        board,
        |hands| {
            hands.press("Queue")?;
            hands.press("Playlists")?;
            act(hands)
        },
    )
}

/// The page of Late night, after `act` did what a person does on it.
fn late_night(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    playlists(renderer, name, board, |hands| {
        hands.press("Late night")?;
        act(hands)
    })
}

fn list(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playlists(renderer, name, board, |_| Ok(()))
}

fn playlist(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    late_night(renderer, name, board, |_| Ok(()))
}

fn menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    late_night(renderer, name, board, |hands| {
        hands.press("Playlist options")?;
        hands.hover("Edit playlist…")
    })
}

fn track_menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    late_night(renderer, name, board, |hands| {
        hands.press_secondary_at(point(px(900.), px(327.)))?;
        hands.hover("Go to album")
    })
}

fn edit(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    late_night(renderer, name, board, |hands| {
        hands.press("Playlist options")?;
        hands.press("Edit playlist…")
    })
}

fn delete(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    late_night(renderer, name, board, |hands| {
        hands.press("Playlist options")?;
        hands.press("Delete playlist…")
    })
}

fn new_playlist(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    playlists(renderer, name, board, |hands| {
        hands.press("New playlist…")?;
        hands.type_text("Sunday morning")
    })
}

fn new_playlist_everyone(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    playlists(renderer, name, board, |hands| {
        hands.press("New playlist…")?;
        hands.press("Everyone")?;
        // The field's label says Name too, above the field.
        hands.press_nth("Name", 1)?;
        hands.type_text("Sunday morning")
    })
}

fn add_to_playlist(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let stage =
        MainWindowStage { host: album::rated_library(), open_album: Some(ALBUM), active: true };
    stage.capture(renderer, name, board, |hands| {
        hands.press_secondary_at(point(px(520.), px(692.)))?;
        hands.hover("Add to playlist")?;
        hands.pass(GpuiMenu::SUBMENU_WAIT)
    })
}
