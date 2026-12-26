use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCreditRole, BridgeImageRef, BridgeLibraryImageType,
    BridgeMergePerson, BridgeMergePreview, BridgeMergeSection, BridgeMergedPage, BridgePersonHead,
    BridgePersonRoleKey, BridgePersonSectionKind, BridgePictureFit, BridgeTermLabel,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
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
    let look = BaeShotLook::COMPONENT;
    let images = window.use_keyed_state("merge-preview-images", cx, |window, cx| {
        let line = OwedAnswers::default();
        let images = Arc::new(FakeImages::new(line.clone()));
        let pixels = ImageStore::<FakeImages>::pixel_width(28., window.scale_factor());
        let content =
            ImageContent::Picture(BridgeCoverImageSource::Library { image: picture(PICTURED) });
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
    let strings = window.use_keyed_state("merge-preview-strings", cx, |_, _| look.strings());
    let images = images.read(cx).clone();
    let preview_of_two =
        MergePreview::new(two_people(), PICTURED.into(), images, strings, look.theme());
    preview(div().w(px(420.)).child(preview_of_two).into_any_element())
}

fn picture(name: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: name.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// Mara Quill and the spelling Mara Quil, and the page they become.
fn two_people() -> BridgeMergePreview {
    let person = |name: &str, picture: Option<BridgeImageRef>, sections| BridgeMergePerson {
        head: BridgePersonHead {
            person_id: name.into(),
            name: name.into(),
            picture,
            also_known_as: None,
            linked: Vec::new(),
            unlinked: Vec::new(),
        },
        sections,
    };
    let section = |kind, count| BridgeMergeSection { kind, count };
    let role = |name: &str| BridgePersonSectionKind::Role {
        heading: BridgeCreditRole {
            role: BridgeTermLabel::Verbatim { text: name.into() },
            qualifiers: Vec::new(),
        },
        role: BridgePersonRoleKey { role: name.to_lowercase(), role_words: None },
    };
    let (albums, works) = (BridgePersonSectionKind::Albums, BridgePersonSectionKind::Works);
    BridgeMergePreview {
        first: person(
            PICTURED,
            Some(picture(PICTURED)),
            vec![
                section(albums.clone(), 24),
                section(works.clone(), 31),
                section(role("Guitar"), 14),
            ],
        ),
        second: person(
            "Mara Quil",
            None,
            vec![section(role("Guitar"), 1), section(role("Producer"), 1)],
        ),
        merged: BridgeMergedPage {
            picture: Some(picture(PICTURED)),
            sections: vec![
                section(albums, 24),
                section(works, 31),
                section(role("Guitar"), 15),
                section(role("Producer"), 1),
            ],
        },
    }
}
