use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCreditLine, BridgeCreditedName, BridgeImageRef,
    BridgeInvalidCandidate, BridgeInvalidReason, BridgeLibraryImageType, BridgePictureFit,
    BridgeSkippedTags,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_release_editing::{GpuiInvalidCandidateCard, ReleaseMetadataLayout};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, ParentElement, Styled,
    Window,
};

use crate::scenes::{board_picture_bytes, component, preview, ComponentDraw};

/// The preview's sample release.
const ALBUM: &str = "Low Tide Hours";

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.invalid-candidate-card.tagged", |w, cx| draw(true, w, cx)),
    component("gpui.component.invalid-candidate-card.no-tags", |w, cx| draw(false, w, cx)),
];

/// The library that answers for the card's cover.
#[derive(Clone)]
struct Covers {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Covers {}

/// Answer the read of the cover and decode it, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let covers = cx.update(|cx| cx.global::<Covers>().clone());
    let settling = cx.update(|cx| Settling::install(cx, covers.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| covers.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

fn draw(tagged: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let cover = BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: "cover".into(),
            version: "1".into(),
            image_type: BridgeLibraryImageType::Cover,
        },
    };
    let covers = window.use_keyed_state("covers", cx, |window, cx| {
        let line = OwedAnswers::default();
        let fake = Arc::new(FakeImages::new(line.clone()));
        let pixels = ImageStore::<FakeImages>::pixel_width(
            ReleaseMetadataLayout::COVER_SIZE.into(),
            window.scale_factor(),
        );
        let content = ImageContent::from(cover.clone());
        fake.answer_image(
            &content,
            pixels,
            BridgePictureFit::Cover,
            Ok(Some(board_picture_bytes(ALBUM))),
        );
        let covers =
            Covers { line, images: ImageStore::new(fake, cx.background_executor().clone()) };
        cx.set_global(covers.clone());
        covers
    });
    let images = covers.read(cx).images.clone();
    let artist = BridgeCreditedName { name: "Mara Quill".into(), join: None, link: None };
    let candidate = BridgeInvalidCandidate {
        candidate_key: b"/watch/untitled 07".to_vec(),
        folder_path: b"/watch/untitled 07".to_vec(),
        source_folder_name: "untitled 07".into(),
        watched_folder_path: b"/watch".to_vec(),
        separable: false,
        reason: BridgeInvalidReason::DamagedAudio { count: 2 },
        tags: tagged.then(|| BridgeSkippedTags {
            album_title: ALBUM.into(),
            artist: Some(BridgeCreditLine { names: vec![artist] }),
        }),
        cover: tagged.then_some(cover),
    };
    let card = GpuiInvalidCandidateCard { id: "card".into(), candidate, theme: look.theme() }
        .element(&images, &look.strings(), window, cx);
    preview(div().w(px(720.)).child(card))
}
