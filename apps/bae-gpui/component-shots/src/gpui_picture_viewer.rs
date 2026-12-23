//! The picked picture beside the pictures sheet's sections.

use bae_gpui_fake_core::{FakeImages, FakePeople};
use bae_gpui_picture_gallery::{GpuiPictureViewer, PicturePick, PictureWriter};
use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, AppContext, Entity, Window};

use crate::{
    gpui_picture_sections::{
        kept_pick, on_sheet, services, source_pick, Sample, NAME, PERSON, SAMPLE,
    },
    scenes::{component, ComponentDraw},
};

/// The preview keeps a copy of Discogs' third picture.
const COPIED: Sample = Sample { copied: Some((2, 3)), ..SAMPLE };

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.picture-viewer.source-picture-picked", |w, cx| {
        draw(COPIED, source_pick((2, 1)), w, cx)
    }),
    component("gpui.component.picture-viewer.kept-picture-picked", |w, cx| {
        draw(COPIED, kept_pick(2), w, cx)
    }),
    component("gpui.component.picture-viewer.main-picture-picked", |w, cx| {
        draw(SAMPLE, kept_pick(1), w, cx)
    }),
    component("gpui.component.picture-viewer.copy-already-kept", |w, cx| {
        draw(COPIED, source_pick((2, 3)), w, cx)
    }),
];

fn draw(sample: Sample, pick: PicturePick, window: &mut Window, cx: &mut App) -> AnyElement {
    let viewer: Entity<Entity<GpuiPictureViewer<FakePeople, FakeImages>>> =
        window.use_keyed_state("picture-viewer", cx, |window, cx| {
            let services = services(sample, window, cx);
            let writer = cx.new(|_| PictureWriter::new(services.clone(), PERSON.into()));
            cx.new(|cx| {
                let mut viewer =
                    GpuiPictureViewer::new(services, PERSON.into(), NAME.into(), writer, cx);
                viewer.show(Some(pick), window, cx);
                viewer
            })
        });
    on_sheet(viewer.read(cx).clone())
}
