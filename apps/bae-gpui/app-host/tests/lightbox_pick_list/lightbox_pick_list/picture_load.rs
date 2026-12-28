//! The load through which the lightbox and the app's other pictures ask for their copies.

use std::sync::Arc;

use bae_gpui_bae_kit::{BridgePictureFit, BridgePictureTurn};
use bae_gpui_bae_kit_services::{ImageResult, ImageStore};
use bae_gpui_components::PictureLoad;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_test_support::Settling;
use gpui::{px, AppContext as _, Context, RenderImage, TestAppContext};

use crate::pictures::cover;

use super::picture;

const SCALE: f32 = 2.;

/// One picture's place, which asks for a copy at each size it gets.
struct Place(Option<PictureLoad<FakeImages>>);

impl Place {
    fn ask(&mut self, images: &ImageStore<FakeImages>, side: f32, cx: &mut Context<Self>) {
        let load = PictureLoad::ask_after(
            self.0.take(),
            images,
            cover("front", "1"),
            px(side),
            BridgePictureFit::Contain,
            SCALE,
            BridgePictureTurn::Focused,
            cx,
            Self::answered,
        );
        self.0 = Some(load);
    }

    fn answered(&mut self, answer: ImageResult, _cx: &mut Context<Self>) {
        self.0.as_mut().expect("the place has a load").answer(answer);
    }

    fn picture(&self) -> Arc<RenderImage> {
        let shown = self.0.as_ref().and_then(PictureLoad::image);
        shown.expect("the place shows a picture").clone()
    }
}

#[gpui::test]
async fn another_size_of_the_same_image_keeps_the_picture_until_it_arrives(
    cx: &mut TestAppContext,
) {
    let line = OwedAnswers::default();
    let fake = Arc::new(FakeImages::new(line.clone()));
    for (side, pixels) in [(400., 64), (800., 128)] {
        fake.answer_image(
            &cover("front", "1"),
            ImageStore::<FakeImages>::pixel_width(side, SCALE),
            BridgePictureFit::Contain,
            Ok(Some(picture(pixels, pixels))),
        );
    }
    let images = ImageStore::new(fake, cx.executor());
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let settle = |cx: &TestAppContext| {
        settling.wait(cx, |_| images.unanswered_images()).unwrap();
    };
    let place = cx.new(|_| Place(None));
    place.update(cx, |place, cx| place.ask(&images, 400., cx));
    settle(cx);
    let small = place.read_with(cx, |place, _| place.picture());

    line.hold("fetch_library_image_bytes");
    place.update(cx, |place, cx| place.ask(&images, 800., cx));
    cx.run_until_parked();
    assert!(Arc::ptr_eq(&place.read_with(cx, |place, _| place.picture()), &small));

    line.release("fetch_library_image_bytes");
    settle(cx);
    let large = place.read_with(cx, |place, _| place.picture());
    assert!(large.size(0).width > small.size(0).width);
}
