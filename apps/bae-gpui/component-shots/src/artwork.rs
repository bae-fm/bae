use crate::scenes::{board_picture, component, preview, ComponentDraw};
use bae_gpui_components::{Artwork, ArtworkMask, ArtworkShadow};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, Window};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.artwork.cover", |window, cx| draw(|art| art, window, cx)),
    component("gpui.component.artwork.ring", |window, cx| {
        draw(|art| Artwork { selected: true, ..art }, window, cx)
    }),
    component("gpui.component.artwork.shadow-tile", |window, cx| {
        draw(|art| Artwork { shadow: Some(ArtworkShadow::Tile), ..art }, window, cx)
    }),
    component("gpui.component.artwork.shadow-bar", |window, cx| {
        draw(|art| Artwork { shadow: Some(ArtworkShadow::Bar), ..art }, window, cx)
    }),
    component("gpui.component.artwork.missing", |_, cx| {
        preview(Artwork::square(px(120.), BaeShotLook::COMPONENT.theme()).face(None, None, cx))
    }),
    component("gpui.component.artwork.round", |window, cx| {
        draw(|art| Artwork { mask: ArtworkMask::Round, ..art }, window, cx)
    }),
];

fn draw(style: impl FnOnce(Artwork) -> Artwork, window: &mut Window, cx: &mut App) -> AnyElement {
    let artwork = style(Artwork::square(px(120.), BaeShotLook::COMPONENT.theme()));
    let image = board_picture("Low Tide Hours", artwork.side, window, cx);
    preview(artwork.face(Some(image), None, cx))
}
