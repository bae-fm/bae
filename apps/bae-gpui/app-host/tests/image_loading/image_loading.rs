mod image_store_pending_tests;
mod image_store_tests;
mod picture_tile_failure_tests;
mod picture_tiles_tests;

use bae_gpui_bae_kit::{BridgePictureFit, ImageTurn};
use bae_gpui_bae_kit_services::{ImageContent, ImageRequest, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;
use std::{cell::RefCell, rc::Rc, sync::Arc};

use crate::pictures::{blank_png, cover, png};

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

    /// Load `content` for a slot `pixels` wide that crops it, as a row's cover does.
    fn load(&self, content: ImageContent, pixels: u32, cx: &TestAppContext) -> ImageResult {
        let request =
            self.store.request(content, pixels, BridgePictureFit::Cover, ImageTurn::Visible);
        self.await_request(request, cx)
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
