mod image_store_pending_tests;
mod image_store_tests;
mod picture_tile_failure_tests;
mod picture_tiles_tests;

use bae_gpui_bae_kit::{BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType, ImageTurn};
use bae_gpui_bae_kit_services::{ImageContent, ImageRequest, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub(super) fn cover(id: &str, version: &str) -> ImageContent {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: id.into(),
            version: version.into(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
    .into()
}

pub(super) fn png() -> Vec<u8> {
    // A 1 × 1 opaque red RGBA image.
    vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240,
        31, 0, 5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ]
}

type Picture = Arc<gpui::RenderImage>;

struct Fixture {
    line: OwedAnswers,
    fake: Arc<FakeImages>,
    store: ImageStore<FakeImages>,
    settling: Settling,
    work: ViewWorkCounter,
}

impl Fixture {
    fn new(cx: &TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let fake = Arc::new(FakeImages::new(line.clone()));
        let store = ImageStore::new(fake.clone(), cx.executor());
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        Self { line, fake, store, settling, work }
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.store.unanswered_images()).unwrap();
        WorkBudget::discrete("Read image data")
            .allow_draws(0, "The test opens no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn load(&self, content: ImageContent, pixels: u32, cx: &TestAppContext) -> ImageResult {
        self.await_request(self.store.request(content, pixels, ImageTurn::Visible), cx)
    }

    fn await_request(&self, request: ImageRequest<FakeImages>, cx: &TestAppContext) -> ImageResult {
        let result = Rc::new(RefCell::new(None));
        let record = result.clone();
        cx.foreground_executor()
            .spawn(async move {
                let answer = request.result().await;
                *record.borrow_mut() = Some(answer);
            })
            .detach();
        self.settle(cx);
        Rc::try_unwrap(result)
            .expect("the presentation task dropped its record")
            .into_inner()
            .expect("the image request answered")
    }
}
