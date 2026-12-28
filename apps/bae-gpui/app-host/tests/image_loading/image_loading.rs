mod image_store_pending_tests;
mod image_store_tests;
mod picture_tile_failure_tests;
mod picture_tiles_tests;

use bae_gpui_bae_kit::{diagnostics::AppBug, BridgePictureFit, BridgePictureTurn};
use bae_gpui_bae_kit_services::{ImageContent, ImageRequest, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;
use std::{cell::RefCell, rc::Rc, sync::Arc};

use crate::pictures::{blank_png, cover, png};
use bae_gpui_app_host::answer::answer_of;

type Picture = Arc<gpui::RenderImage>;

struct Fixture {
    /// The bugs reported, as the log words them.
    bugs: Rc<RefCell<Vec<String>>>,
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
        Self { bugs: Rc::default(), line, fake, store, settling, work }
    }

    fn report_bug(&self) -> Rc<dyn Fn(AppBug)> {
        let bugs = self.bugs.clone();
        Rc::new(move |bug| bugs.borrow_mut().push(bug.to_string()))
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
        let request = self.store.request(
            content,
            pixels,
            BridgePictureFit::Cover,
            BridgePictureTurn::Visible,
        );
        self.await_request(request, cx)
    }

    fn await_request(&self, request: ImageRequest, cx: &TestAppContext) -> ImageResult {
        let answer = answer_of(async move { request.result().await }, cx);
        self.settle(cx);
        answer.take().expect("the image request answered")
    }
}
