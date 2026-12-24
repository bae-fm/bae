use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeFileVersion, BridgeMappingImage, BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_release_editing::{GpuiImportImages, ImportImageList};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::{
    gpui_presentations::strings,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

/// Each picture's file name, with the board artwork it shows.
const SEVERAL: &[(&str, &str)] = &[
    ("cover.jpg", "Low Tide Hours"),
    ("back.jpg", "Low Tide Hours back"),
    ("disc.jpg", "Low Tide Hours disc"),
];
const ONE: &[(&str, &str)] = &[("cover.jpg", "Low Tide Hours")];

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.import-images.several", |w, cx| draw(SEVERAL, w, cx)),
    component("gpui.component.import-images.one", |w, cx| draw(ONE, w, cx)),
];

/// The library that answers for the pictures.
#[derive(Clone)]
struct Pictures {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Pictures {}

/// Answer the reads of the pictures and decode them, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let pictures = cx.update(|cx| cx.global::<Pictures>().clone());
    let settling = cx.update(|cx| Settling::install(cx, pictures.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| pictures.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

fn draw(files: &'static [(&str, &str)], window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let rows: Vec<BridgeMappingImage> = files
        .iter()
        .map(|(name, _)| BridgeMappingImage {
            file_id: (*name).into(),
            name: (*name).into(),
            file: BridgeFileVersion { path: name.as_bytes().to_vec(), size: 1, modified_at_ns: 0 },
        })
        .collect();
    let pictures = window.use_keyed_state("pictures", cx, |window, cx| {
        let line = OwedAnswers::default();
        let fake = Arc::new(FakeImages::new(line.clone()));
        let pixels = ImageStore::<FakeImages>::pixel_width(128., window.scale_factor());
        for (row, (_, artwork)) in rows.iter().zip(files) {
            let source = BridgeCoverImageSource::Local { file: row.file.clone() };
            let content = ImageContent::from(source);
            fake.answer_image(
                &content,
                pixels,
                BridgePictureFit::Cover,
                Ok(Some(board_picture_bytes(artwork))),
            );
        }
        let pictures =
            Pictures { line, images: ImageStore::new(fake, cx.background_executor().clone()) };
        cx.set_global(pictures.clone());
        pictures
    });
    let list = ImportImageList::Folder {
        key: b"folder".to_vec(),
        images: rows.into(),
        open: Rc::new(|_, _, _| {}),
    };
    let images = pictures.read(cx).images.clone();
    let images = GpuiImportImages::new(list, images, strings(window, cx), look.theme());
    preview(div().w(px(842.)).child(images)).into_any_element()
}
