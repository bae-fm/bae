use crate::scenes::{board_picture, component, preview, ComponentDraw};
use bae_gpui_components::{Artwork, ArtworkMask, Avatar};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, Window};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.avatar.initials", |_, cx| {
        preview(Avatar::initials("MQ".into(), style(), cx))
    }),
    component("gpui.component.avatar.picture", picture),
];

fn style() -> Artwork {
    Artwork { mask: ArtworkMask::Round, ..Artwork::square(px(32.), BaeShotLook::COMPONENT.theme()) }
}

fn picture(window: &mut Window, cx: &mut App) -> AnyElement {
    let style = style();
    let image = board_picture("Mara Quill", style.side, window, cx);
    preview(style.face(Some(image), None, cx))
}
