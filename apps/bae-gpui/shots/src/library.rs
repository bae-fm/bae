//! The library's views in the main window, with what its boards show over them.

mod people;
mod person_editor;
mod person_lightbox;
mod person_link;
mod person_merge;
mod person_pictures;
mod work;

use std::time::Duration;

use bae_gpui_app_host::SceneHands;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::{
    album as album_fixture,
    library::{self as fixture, Listing},
    main_window::ALBUM,
};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::px;

use crate::{shot, Draw};

pub(super) const SCENES: &[&[Scene<Draw>]] = &[
    &VIEWS,
    &people::SCENES,
    &person_editor::SCENES,
    &person_lightbox::SCENES,
    &person_link::SCENES,
    &person_merge::SCENES,
    &person_pictures::SCENES,
    &work::SCENES,
];

/// How long the pointer rests on a control before its help tag shows.
const HELP_TAG_DELAY: Duration = Duration::from_millis(500);

const VIEWS: [Scene<Draw>; 18] = [
    shot("gpui.library.albums", albums),
    shot("gpui.library.albums.empty", empty),
    shot("gpui.library.albums.no-covers", no_covers),
    shot("gpui.library.albums.scrolled", scrolled),
    shot("gpui.library.albums.sorted-two-fields", sorted_two_fields),
    shot("gpui.library.view-menu", view_menu),
    shot("gpui.library.albums.album-open", album_open),
    shot("gpui.library.albums.album-open-more-detail", album_open_more_detail),
    shot("gpui.library.albums.album-two-releases", album_two_releases),
    shot("gpui.library.albums.album-not-on-this-device", album_not_on_this_device),
    shot("gpui.library.artists.empty", artists_empty),
    shot("gpui.library.composers.empty", composers_empty),
    shot("gpui.library.composers", composers),
    shot("gpui.library.albums.grouped", grouped),
    shot("gpui.library.albums.grouped-scrolled", grouped_scrolled),
    shot("gpui.library.albums.inactive", inactive),
    shot("gpui.library.albums.failed", albums_failed),
    shot("gpui.library.view-failed", view_failed),
];

/// The window over `host` after `act`.
fn window(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let stage = MainWindowStage { host, open_album: None, active: true };
    stage.capture(renderer, name, board, act)
}

/// [`window`] over `library` while the boards' track plays.
fn playing(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library);
    window(renderer, name, board, host, act)
}

fn grid() -> FakeLibrary {
    fixture::listing(Listing { albums: fixture::albums(), ..Listing::default() })
}

fn albums(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playing(r, name, board, grid(), |_| Ok(()))
}

fn empty(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::idle(fixture::listing(Listing::default()));
    let host = FakeBridgeHost::with_library(library);
    window(r, name, board, host, |_| Ok(()))
}

fn no_covers(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let mut albums = fixture::albums();
    for index in [1, 2, 5] {
        albums[index].album.cover = None;
    }
    let library = fixture::listing(Listing { albums, ..Listing::default() });
    playing(r, name, board, library, |_| Ok(()))
}

fn scrolled(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library =
        fixture::listing(Listing { albums: fixture::scrolled_albums(), ..Listing::default() });
    playing(r, name, board, library, |hands| {
        hands.scroll("Paper Lanterns", px(296.))?;
        // Off the grid, whose card under the pointer and scroll thumb the board does not draw.
        hands.hover("1:42")
    })
}

fn sorted_two_fields(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playing(r, name, board, grid(), |hands| {
        hands.press("Date added")?;
        hands.press("Artist")?;
        // The pill's arrow says the direction it sorts in.
        hands.press("Descending")?;
        hands.press("Add sort criterion")?;
        hands.press("Year")?;
        // The second pill's arrow, which sorts by year with the newest first.
        hands.press_nth("Ascending", 1)
    })
}

fn view_menu(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playing(r, name, board, grid(), |hands| {
        hands.press("Albums")?;
        hands.hover("Artists")
    })
}

fn album_open(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = album_fixture::library();
    window(r, name, board, host, |hands| hands.press(ALBUM))
}

fn album_open_more_detail(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = album_fixture::library_with_more_detail();
    window(r, name, board, host, |hands| hands.press(ALBUM))
}

fn album_two_releases(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::two_releases();
    window(r, name, board, host, |hands| hands.press(ALBUM))
}

fn album_not_on_this_device(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = album_fixture::storage::on_another_device();
    window(r, name, board, host, |hands| {
        hands.press(ALBUM)?;
        hands.hover("Not on this device")?;
        hands.pass(HELP_TAG_DELAY)
    })
}

/// The view `view`, chosen in the heading's view menu.
fn choose_view(hands: &mut SceneHands<'_>, view: &str) -> gpui::Result<()> {
    hands.press("Albums")?;
    hands.press(view)
}

fn artists_empty(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playing(r, name, board, grid(), |hands| choose_view(hands, "Artists"))
}

fn composers_empty(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playing(r, name, board, grid(), |hands| choose_view(hands, "Composers"))
}

fn composers(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::listing(Listing {
        albums: fixture::albums(),
        composers: fixture::composers(),
        ..Listing::default()
    });
    playing(r, name, board, library, |hands| choose_view(hands, "Composers"))
}

fn grouped(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::listing(fixture::grouped());
    playing(r, name, board, library, |hands| hands.press("Group by artist"))
}

fn grouped_scrolled(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::listing(fixture::grouped_long());
    playing(r, name, board, library, |hands| {
        hands.press("Group by artist")?;
        hands.scroll("Field Recordings", px(160.))?;
        // Off the grid, whose card under the pointer and scroll thumb the board does not draw.
        hands.hover("1:42")
    })
}

fn inactive(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(grid());
    let stage = MainWindowStage { host, open_album: None, active: false };
    stage.capture(r, name, board, |_| Ok(()))
}

fn albums_failed(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::unreadable(fixture::idle(grid()));
    let host = FakeBridgeHost::with_library(library);
    window(r, name, board, host, |_| Ok(()))
}

fn view_failed(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    playing(r, name, board, fixture::unreadable(grid()), |hands| hands.press("Details"))
}
