use bae_gpui_library_browse::GpuiArtistAlbumGrid;
use bae_gpui_shots_harness::Scene;
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.artist-album-grid.three-albums", draw)];

/// The board's width of the grid.
const WIDTH: gpui::Pixels = px(480.);

fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    let grid = GpuiArtistAlbumGrid::new(WIDTH);
    let row = grid.row(0, 3, |_| {
        Some(
            div()
                .w_full()
                .aspect_square()
                // A grid's one cell stretches the slot to the square.
                .grid()
                .child(preview_slot("Album", cx))
                .into_any_element(),
        )
    });
    preview(div().w(WIDTH).child(row))
}
