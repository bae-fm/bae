use std::sync::Arc;

use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_cells::GpuiReleaseCell;
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::{
    gpui_picture_sections,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

/// The album the preview's cell names.
const ALBUM: &str = "Low Tide Hours";

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.release-cell.default", draw)];

fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let images = window.use_keyed_state("release-cell-images", cx, |_, cx| {
        let line = OwedAnswers::default();
        let images = Arc::new(FakeImages::new(line.clone()));
        let source = BridgeCoverImageSource::Library { image: cover() };
        images.answer_picture_at_every_size(&source, Ok(Some(board_picture_bytes(ALBUM))));
        let images = ImageStore::new(images, cx.background_executor().clone());
        gpui_picture_sections::stage(line, images.clone(), cx);
        images
    });
    let images = images.read(cx).clone();
    let look = BaeShotLook::COMPONENT;
    let cover = cover();
    let cell = GpuiReleaseCell { title: ALBUM.into(), cover: Some(&cover) };
    let cell = cell.element(&images, &look.strings(), look.theme(), window, cx);
    preview(div().w_full().px(ThemeSpace::EDGE).child(cell))
}

fn cover() -> BridgeImageRef {
    BridgeImageRef {
        id: ALBUM.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}
