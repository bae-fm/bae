//! The open album in the main window, with what its boards show over it.

pub(crate) mod save_as;

use bae_gpui_app_host::SceneHands;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::{
    album::{self as fixture, editor, lightbox, storage},
    main_window::ALBUM,
};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 22] = [
    shot("gpui.album.change-cover", change_cover),
    shot("gpui.album.change-cover.no-linked-release", change_cover_no_linked_release),
    shot("gpui.album.delete-album", delete_album),
    shot("gpui.album.delete-release", delete_release),
    shot("gpui.album.edit", edit),
    shot("gpui.album.edit.country", edit_country),
    shot("gpui.album.edit.cue-image", edit_cue_image),
    shot("gpui.album.edit.musicbrainz-busy", edit_musicbrainz_busy),
    shot("gpui.album.edit.save-waiting-on-musicbrainz", edit_save_waiting),
    shot("gpui.album.lightbox", lightbox_on_the_cover),
    shot("gpui.album.lightbox.catalogs-loading", lightbox_catalogs_loading),
    shot("gpui.album.lightbox.failed", lightbox_failed),
    shot("gpui.album.lightbox.no-stored-list", lightbox_no_stored_list),
    shot("gpui.album.lightbox.zoom-failed", lightbox_zoom_failed),
    shot("gpui.album.menu", menu),
    shot("gpui.album.record-sides", record_sides),
    shot("gpui.album.storage", storage_in_the_cloud),
    shot("gpui.album.storage.move-failed", storage_move_failed),
    shot("gpui.album.storage.on-another-mac", storage_on_another_device),
    shot("gpui.album.storage.unpin", storage_unpin),
    shot("gpui.album.storage.uploading", storage_uploading),
    shot("gpui.album.track-menu.rate", track_menu_rate),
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

/// The release editor over the page of the album that the editor boards open, in the library
/// `host`, after `act` did what the scene shows over it.
fn open_editor(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let stage = MainWindowStage { host, open_album: Some(editor::ALBUM.title), active: true };
    stage.capture(renderer, name, board, |hands| {
        choose_in_album_menu(hands, "Edit…")?;
        act(hands)
    })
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

fn edit(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::library(), |_| Ok(()))
}

fn edit_country(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::library(), |hands| hands.press("United States"))
}

fn edit_cue_image(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::cue_image(), |_| Ok(()))
}

/// The editor while it reads a release picked on Find online, which closes on the pick, and
/// MusicBrainz is busy.
fn edit_musicbrainz_busy(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::applying_while_busy(), |hands| {
        hands.press("Automatic")?;
        hands.host.line.hold("apply_release_edit_catalog");
        // The European pressing's row: the folder's catalog number is also a chip above it.
        hands.press("Europe")
    })
}

/// The editor while its save waits on a busy MusicBrainz.
fn edit_save_waiting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::saving_while_busy(), |hands| {
        hands.host.line.hold("save_release_edit");
        hands.press("Save")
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

fn change_cover(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = editor::choosing_a_cover(true);
    open_editor(renderer, name, board, host, |hands| hands.press("Change cover"))
}

fn change_cover_no_linked_release(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = editor::choosing_a_cover(false);
    open_editor(renderer, name, board, host, |hands| hands.press("Change cover"))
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

fn track_menu_rate(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    // The first track's row, where the board's menu has its corner.
    open_album(renderer, name, board, fixture::rated_library(), |hands| {
        hands.press_secondary_at(point(px(520.), px(676.)))?;
        hands.press("Rate")
    })
}
