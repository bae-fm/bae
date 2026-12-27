//! The picked picture beside the pictures sheet's sections.

use std::rc::Rc;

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
/// The second kept picture is one bae copied from Discogs.
const COPIED_FROM_DISCOGS: Sample = Sample { discogs_copy: Some(2), ..COPIED };

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.picture-viewer.source-picture-picked", |w, cx| {
        draw(COPIED, source_pick((2, 1)), w, cx)
    }),
    component("gpui.component.picture-viewer.commons-picture-picked", |w, cx| {
        draw(COPIED, source_pick((1, 1)), w, cx)
    }),
    component("gpui.component.picture-viewer.kept-picture-picked", |w, cx| {
        draw(COPIED_FROM_DISCOGS, kept_pick(2), w, cx)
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
                let open = Rc::new(|_, _: &mut Window, _: &mut App| {
                    unreachable!("a shot presses nothing")
                });
                let mut viewer =
                    GpuiPictureViewer::new(services, PERSON.into(), NAME.into(), writer, open, cx);
                viewer.show(Some(pick), window, cx);
                viewer
            })
        });
    on_sheet(viewer.read(cx).clone())
}
