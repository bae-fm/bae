use bae_gpui_components::{AlbumSketchLevel, GpuiAlbumSketch};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::AnyElement;

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.album-sketch.less", |_, _| draw(AlbumSketchLevel::Less)),
    component("gpui.component.album-sketch.more", |_, _| draw(AlbumSketchLevel::More)),
];

fn draw(level: AlbumSketchLevel) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    preview(GpuiAlbumSketch(level).element(look.theme(), &look.strings()))
}
