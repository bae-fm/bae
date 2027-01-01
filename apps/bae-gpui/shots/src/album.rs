//! The open album in the main window, with what its boards show over it.

pub(crate) mod details;
pub(crate) mod editor;
pub(crate) mod rating;
pub(crate) mod save_as;

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::BridgeOriginalProblem;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::{
    album::{self as fixture, lightbox, storage},
    main_window::ALBUM,
};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 20] = [
    shot("gpui.album.delete-album", delete_album),
    shot("gpui.album.delete-release", delete_release),
    shot("gpui.album.lightbox", lightbox_on_the_cover),
    shot("gpui.album.lightbox.catalogs-loading", lightbox_catalogs_loading),
    shot("gpui.album.lightbox.failed", lightbox_failed),
    shot("gpui.album.lightbox.no-stored-list", lightbox_no_stored_list),
    shot("gpui.album.lightbox.zoom-failed", lightbox_zoom_failed),
    shot("gpui.album.menu", menu),
    shot("gpui.album.play-picked-tracks", play_picked_tracks),
    shot("gpui.album.record-sides", record_sides),
    shot("gpui.album.storage", storage_in_the_cloud),
    shot("gpui.album.storage.kept-here", |renderer, name, board| {
        open_storage(renderer, name, board, storage::kept_here(None))
    }),
    shot("gpui.album.storage.kept-on", |renderer, name, board| {
        open_storage(renderer, name, board, storage::kept_on())
    }),
    shot("gpui.album.storage.kept-on-original-missing", |renderer, name, board| {
        open_storage(renderer, name, board, storage::pin_waits_for_original())
    }),
    shot("gpui.album.storage.move-failed", storage_move_failed),
    shot("gpui.album.storage.on-another-mac", storage_on_another_device),
    shot("gpui.album.storage.original-changed", |renderer, name, board| {
        let host = storage::kept_here(Some(BridgeOriginalProblem::Changed));
        open_storage(renderer, name, board, host)
    }),
    shot("gpui.album.storage.original-missing", |renderer, name, board| {
        let host = storage::kept_here(Some(BridgeOriginalProblem::Missing));
        open_storage(renderer, name, board, host)
    }),
    shot("gpui.album.storage.unpin", storage_unpin),
    shot("gpui.album.storage.uploading", storage_uploading),
];

/// The open album of `host`'s library on `renderer`, after `act` did on it what the scene
/// shows, as a person does.
fn open_album(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let stage = MainWindowStage { host, open_album: Some(ALBUM), active: true };
    stage.capture(renderer, name, board, act)
}

/// Opens the menu of the open album's page, whose button paints after the one on each of the
/// grid's four cards.
fn open_album_menu(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    hands.press_nth("Album options", 4)
}

/// Chooses `item` in the menu of the open album's page.
fn choose_in_album_menu(hands: &mut SceneHands<'_>, item: &str) -> gpui::Result<()> {
    open_album_menu(hands)?;
    hands.press(item)
}

fn menu(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, fixture::library(), |hands| {
        open_album_menu(hands)?;
        hands.hover("Manage storage…")
    })
}

fn delete_album(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, fixture::library(), |hands| {
        choose_in_album_menu(hands, "Delete album…")
    })
}

fn delete_release(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, fixture::library(), |hands| {
        choose_in_album_menu(hands, "Delete release")
    })
}

/// Three tracks picked with the key that adds to a selection, and the menu that acts on them.
fn play_picked_tracks(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, fixture::library_with_playlists(), |hands| {
        hands.press_adding("The Long Way Home")?;
        // The fourth track's row, by its length, which the now playing bar says after it. Its
        // title is the album's too.
        hands.press_adding("5:03")?;
        hands.press_adding("Tin Roof")?;
        // On the second track's row, one of the three.
        hands.press_secondary_at(point(px(520.), px(732.)))?;
        hands.hover("Play 3 tracks")
    })
}

fn record_sides(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    // The board draws the library scrolled until its heading is collapsed.
    open_album(renderer, name, board, fixture::record(), |hands| {
        hands.scroll("Paper Lanterns", px(64.))
    })
}

/// The lightbox of the release of `host`'s open album, which the cover of the album's panel
/// opens, after `act` did what the scene shows in it.
fn open_lightbox(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, host, |hands| {
        hands.press_at(point(px(218.), px(720.)))?;
        act(hands)
    })
}

fn lightbox_on_the_cover(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_lightbox(renderer, name, board, lightbox::library(), |_| Ok(()))
}

fn lightbox_catalogs_loading(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_lightbox(renderer, name, board, lightbox::catalogs_loading(), |_| Ok(()))
}

fn lightbox_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_lightbox(renderer, name, board, lightbox::failed(), |hands| {
        // To the strip's end, where Discogs's front is the one front in view.
        hands.scroll("back.jpg", px(3000.))?;
        hands.press("Front")
    })
}

fn lightbox_no_stored_list(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_lightbox(renderer, name, board, lightbox::no_stored_list(), |_| Ok(()))
}

fn lightbox_zoom_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_lightbox(renderer, name, board, lightbox::zoom_failed(), |_| Ok(()))
}

/// The Storage sheet of the release of `host`'s open album.
fn open_storage(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, host, |hands| choose_in_album_menu(hands, "Manage storage…"))
}

fn storage_in_the_cloud(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_storage(renderer, name, board, storage::cloud())
}

fn storage_move_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_storage(renderer, name, board, storage::move_failed())
}

fn storage_on_another_device(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_storage(renderer, name, board, storage::on_another_device())
}

fn storage_unpin(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, storage::pinned(), |hands| {
        choose_in_album_menu(hands, "Manage storage…")?;
        hands.press("Unpin")
    })
}

fn storage_uploading(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_storage(renderer, name, board, storage::uploading())
}
