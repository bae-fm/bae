use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeCoverImageSource, BridgePictureFit};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_fixtures::{library::person_merge, main_window::cover};
use bae_gpui_library_browse::MergePreview;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_picture_sections,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

/// The person whose picture both they and the merged page show.
const PICTURED: &str = "Mara Quill";

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.merge-preview.two-people", draw)];

fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let images = window.use_keyed_state("merge-preview-images", cx, |window, cx| {
        let line = OwedAnswers::default();
        let images = Arc::new(FakeImages::new(line.clone()));
        let pixels = ImageStore::<FakeImages>::pixel_width(28., window.scale_factor());
        let content =
            ImageContent::Picture(BridgeCoverImageSource::Library { image: cover(PICTURED) });
        images.answer_image(
            &content,
            pixels,
            BridgePictureFit::Cover,
            Ok(Some(board_picture_bytes(PICTURED))),
        );
        let images = ImageStore::new(images, cx.background_executor().clone());
        gpui_picture_sections::stage(line, images.clone(), cx);
        images
    });
    let strings =
        window.use_keyed_state("merge-preview-strings", cx, |_, _| BaeShotLook::strings());
    let images = images.read(cx).clone();
    let preview_of_two = MergePreview::new(
        person_merge::preview(),
        PICTURED.into(),
        images,
        strings,
        BaeShotLook::theme(),
    );
    preview(div().w(px(420.)).child(preview_of_two).into_any_element())
}
