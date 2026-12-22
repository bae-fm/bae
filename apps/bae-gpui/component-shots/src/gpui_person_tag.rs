use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_components::{Artwork, ArtworkMask, Avatar, GpuiPersonTag};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.person-tag.resting", |_, cx| draw(false, cx)),
    component("gpui.component.person-tag.strong", |_, cx| draw(true, cx)),
];

fn draw(strong: bool, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let style = Artwork {
        mask: ArtworkMask::Round,
        ..Artwork::square(GpuiPersonTag::picture_side(strong), theme)
    };
    preview(GpuiPersonTag { name: "Ana".into(), strong }.element(
        Avatar::initials("A".into(), style),
        theme,
        TextDirection::LeftToRight,
        cx,
    ))
}
