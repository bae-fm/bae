use bae_gpui_bae_kit::{theme::ThemeSpace, BridgeAlbum, BridgeAlbumAppearance, BridgeCreditLine};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_library_browse::{GpuiArtistAlbumGrid, GpuiArtistAlbumTile};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{board_picture, component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.artist-album-tile.default", |window, cx| draw(false, window, cx)),
    component("gpui.component.artist-album-tile.unplayable", |window, cx| draw(true, window, cx)),
];

const ALBUMS: [(&str, i32); 3] =
    [("Low Tide Hours", 1992), ("Field Recordings", 1979), ("Northbound", 1974)];

/// The board's three tiles, of which the first is unplayable when `unplayable`
/// is true.
fn draw(unplayable: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let width = window.viewport_size().width;
    let grid = GpuiArtistAlbumGrid::new(width);
    let rows = (0..grid.rows(ALBUMS.len())).map(|row| {
        grid.row(row, ALBUMS.len(), |position| {
            let (title, year) = ALBUMS[position];
            let entry = appearance(title, year, unplayable && position == 0);
            let tile = GpuiArtistAlbumTile {
                control: Control::new(
                    title,
                    GpuiArtistAlbumTile::name(&entry, &strings),
                    &cx.focus_handle(),
                ),
                entry: &entry,
                theme,
            };
            let artwork = tile.artwork(grid.widest_tile());
            let picture = board_picture(title, artwork.side, window, cx);
            let cover = artwork.face(Some(picture), None, cx);
            Some(tile.element(cover, &strings, |_, _| {}, cx))
        })
    });
    preview(div().w_full().flex().flex_col().gap(ThemeSpace::GROUP).children(rows))
}

fn appearance(title: &str, year: i32, unplayable: bool) -> BridgeAlbumAppearance {
    BridgeAlbumAppearance {
        album: BridgeAlbum {
            id: title.into(),
            title: title.into(),
            year: Some(year),
            is_compilation: false,
            artist_line: BridgeCreditLine { names: Vec::new() },
            primary_release_id: title.into(),
            cover: None,
        },
        primary_release_unplayable: unplayable,
        display_artist_line: None,
    }
}
