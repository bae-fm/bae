use crate::scenes::{board_picture, component, preview, ComponentDraw};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::{Artwork, ArtworkMask, PictureTile, PictureTileChip};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, Window};

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.picture-tile.square", |window, cx| {
        draw(false, false, None, false, window, cx)
    }),
    component("gpui.component.picture-tile.round", |window, cx| {
        draw(true, false, None, false, window, cx)
    }),
    component("gpui.component.picture-tile.main", |window, cx| {
        draw(true, false, Some(PictureTileChip::Main), false, window, cx)
    }),
    component("gpui.component.picture-tile.kept-chip", |window, cx| {
        draw(false, false, Some(PictureTileChip::Kept), false, window, cx)
    }),
    component("gpui.component.picture-tile.selected", |window, cx| {
        draw(false, true, None, false, window, cx)
    }),
    component("gpui.component.picture-tile.button", |window, cx| {
        draw(false, false, None, true, window, cx)
    }),
    component("gpui.component.picture-tile.another-picture", |window, cx| {
        draw(false, false, None, false, window, cx)
    }),
];

fn draw(
    round: bool,
    selected: bool,
    chip: Option<PictureTileChip>,
    button: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let mut artwork = Artwork { selected, ..Artwork::square(px(72.), look.theme()) };
    if round {
        artwork.mask = ArtworkMask::Round;
    }
    let image = board_picture("Juno Vale", artwork.side, window, cx);
    let tile = PictureTile { artwork, chip };
    let tile = if button {
        tile.button(
            Control::new("source-picture", "Discogs", &cx.focus_handle()),
            |style| style.face(Some(image), None, cx),
            |_, _| {},
            &look.strings(),
            cx,
        )
    } else {
        tile.element(|style| style.face(Some(image), None, cx), &look.strings(), cx)
    };
    preview(tile)
}
