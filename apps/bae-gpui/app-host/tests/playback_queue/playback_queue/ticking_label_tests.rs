use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::fonts::{load_bundled_fonts, TEXT_FAMILY};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, TickingLabel};
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{
    WorkBudget, TICKING_LABEL_FONT_LOSS_DRAWS, TICKING_LABEL_TEXT_DRAWS, TICKING_LABEL_WIDTH_DRAWS,
};
use gpui::{
    div, font, px, rgb, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Styled, TestAppContext, TestDispatcher, TextAlign, Window,
    WindowOptions,
};
use gpui_renderer_wgpu::CosmicTextSystem;

struct Row {
    label: Entity<TickingLabel>,
}

impl Render for Row {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .flex()
                .child(self.label.clone())
                .child(div().debug_selector(|| "after-clock".into()).w(px(2.)).h(px(2.))),
            cx,
        )
    }
}

struct Fixture {
    cx: TestAppContext,
    window: HarnessWindow,
    label: Entity<TickingLabel>,
    settling: Settling,
    work: ViewWorkCounter,
    bugs: Rc<RefCell<Vec<String>>>,
}

impl Fixture {
    async fn mount(widest: &'static str) -> Self {
        let fonts = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
        load_bundled_fonts(fonts.as_ref()).expect("the fixture uses the shipped fonts");
        let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, fonts);
        let bugs: Rc<RefCell<Vec<String>>> = Rc::default();
        let reported = bugs.clone();
        let (label, settling, work, opening) = cx.update(|cx| {
            let work = ViewWorkCounter::install(cx);
            let settling = Settling::install(cx, OwedAnswers::default());
            let label = cx.new(|_| {
                TickingLabel::new(
                    widest.into(),
                    font(TEXT_FAMILY),
                    px(11.),
                    px(16.),
                    rgb(0xffffff).into(),
                    TextAlign::Right,
                    move |bug| {
                        reported.borrow_mut().push(bug.into());
                    },
                )
            });
            let shown = label.clone();
            let opening = cx.open_window(WindowOptions::default(), move |_, cx| {
                cx.new(|_| Row { label: shown })
            });
            (label, settling, work, opening)
        });
        cx.run_until_parked();
        let window = HarnessWindow::new(opening.await.unwrap().into(), &cx);
        settling.wait(&cx, |_| 0).unwrap();
        work.take();
        Self { cx, window, label, settling, work, bugs }
    }

    fn edge(&mut self) -> Pixels {
        self.window.visual.debug_bounds("after-clock").unwrap().origin.x
    }

    fn check(&self, budget: WorkBudget) {
        self.settling.wait(&self.cx, |_| 0).unwrap();
        budget.check(&self.work.take()).unwrap();
    }
}

#[gpui::test]
async fn new_text_lays_nothing_out(_cx: &mut TestAppContext) {
    let mut test = Fixture::mount("-999:59:59").await;
    let edge = test.edge();
    for text in ["0:01", "12:34", "-1:02:03", ""] {
        test.label.update(&mut test.cx, |label, cx| label.show(text.into(), cx));
        test.check(
            WorkBudget::discrete("Update clock text")
                .allow_draws(TICKING_LABEL_TEXT_DRAWS, "The label's text changes once"),
        );
        assert_eq!(test.edge(), edge);
    }
}

#[gpui::test]
async fn a_new_scale_measures_the_label_again(_cx: &mut TestAppContext) {
    // These words are 41.04 points wide: 41.5 in pixels of half a point, 41.25 in quarters.
    let mut test = Fixture::mount("0:00:00").await;
    let edge = test.edge();
    test.window.scale(4.);
    test.settling.wait(&test.cx, |_| 0).unwrap();
    assert!(test.edge() < edge);
}

#[gpui::test]
async fn new_widest_text_resizes(_cx: &mut TestAppContext) {
    let mut test = Fixture::mount("0:00").await;
    let narrow = test.edge();
    test.label.update(&mut test.cx, |label, cx| {
        label.measure("-8:59:59".into(), Some(font(TEXT_FAMILY)), cx)
    });
    test.check(
        WorkBudget::discrete("Increase the clock width")
            .allow_draws(TICKING_LABEL_WIDTH_DRAWS, "The label's width changes once"),
    );
    assert!(test.edge() > narrow);
}

#[gpui::test]
async fn test_a_label_that_lost_its_font_keeps_its_size(_cx: &mut TestAppContext) {
    let mut test = Fixture::mount("-999:59:59").await;
    let edge = test.edge();
    test.label.update(&mut test.cx, |label, cx| label.measure("0:00".into(), None, cx));
    test.check(
        WorkBudget::discrete("Lose the clock font")
            .allow_draws(TICKING_LABEL_FONT_LOSS_DRAWS, "The last label size is still valid"),
    );
    assert_eq!(test.edge(), edge);
    assert_eq!(&*test.bugs.borrow(), &["The ticking label lost its font"]);
}
