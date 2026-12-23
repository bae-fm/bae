mod async_subscription_reader_tests;
mod cancellable_task_slot_tests;
mod held_while_writing_tests;
mod latest_feed_tests;
mod library_value_tests;
mod paginated_list_tests;
mod screen_subscription_tests;
mod unanswered_count_tests;

use std::{cell::RefCell, ops::Range, rc::Rc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, FastValueGlide, GlideFrames, VisiblePositions,
};
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{
    WorkBudget, FLIPPED_RESIZE_DRAWS, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS,
};
use gpui::{
    canvas, div, fill, point, px, rgb, size, uniform_list, AppContext, Bounds, Context, Entity,
    IntoElement, ParentElement, Pixels, Render, ScrollStrategy, Styled, TestAppContext,
    UniformListScrollHandle, Window, WindowBounds, WindowHandle, WindowOptions,
};

type Reports = Rc<RefCell<Vec<(Range<usize>, usize)>>>;

#[derive(Default)]
pub(super) struct Progress {
    model: FastValueGlide,
    frames: GlideFrames,
}

impl Progress {
    fn deliver(&mut self, fraction: f32, cx: &mut Context<Self>) {
        self.present(Some(fraction), cx);
    }

    pub(super) fn present(&mut self, fraction: Option<f32>, cx: &mut Context<Self>) {
        let arrival =
            if cx.reduce_motion() { FastValueArrival::Current } else { FastValueArrival::Pushed };
        self.model.set(fraction, arrival, cx.background_executor().now());
        cx.notify();
    }

    pub(super) fn model(&self) -> Option<&FastValueGlide> {
        Some(&self.model)
    }
}

impl Render for Progress {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        let fraction = self.model.sample(now, reduced);
        let moving = self.model.is_moving(now, reduced);
        let view = cx.weak_entity();
        let frames = self.frames.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                if let Some(fraction) = fraction {
                    let width = bounds.size.width * fraction;
                    window.paint_quad(fill(
                        Bounds::new(bounds.origin, size(width, bounds.size.height)),
                        rgb(0xff8e35),
                    ));
                }
                frames.paint(
                    bounds.size.width,
                    fraction,
                    moving,
                    view,
                    Progress::model,
                    window,
                    cx,
                );
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .w(px(100.))
        .h(px(2.))
    }
}

struct Grid {
    reports: Reports,
    positions: VisiblePositions,
    scroll: UniformListScrollHandle,
    progress: Entity<Progress>,
}

impl Render for Grid {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let positions = self.positions.clone();
        let list = uniform_list("flipped grid", 3, move |grid_rows, _, _| {
            grid_rows
                .map(|row| div().h(px(20.)).child(positions.marker(row * 3..row * 3 + 3)))
                .collect()
        })
        .track_scroll(&self.scroll)
        .y_flipped(true)
        .flex_1()
        .min_h(px(0.));
        ViewWorkCounter::root(
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(div().h(px(12.)).flex_shrink_0())
                .child(list)
                .child(self.progress.clone()),
            cx,
        )
    }
}

async fn mount(
    cx: &mut TestAppContext,
    height: Pixels,
) -> (WindowHandle<Grid>, Settling, ViewWorkCounter) {
    let (settling, counter) = cx
        .update(|cx| (Settling::install(cx, OwedAnswers::default()), ViewWorkCounter::install(cx)));
    let window = cx
        .update(|cx| {
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(160.), height),
                    ))),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|cx| {
                        let reports: Reports = Rc::default();
                        let recorded = reports.clone();
                        let positions = VisiblePositions::new(8, move |data, _| {
                            let mut reports = recorded.borrow_mut();
                            let report = (data.positions, data.top_position);
                            if reports.last() != Some(&report) {
                                reports.push(report);
                            }
                        });
                        let scroll = UniformListScrollHandle::new();
                        scroll.scroll_to_item_strict(2, ScrollStrategy::Top);
                        Grid {
                            reports,
                            positions,
                            scroll,
                            progress: cx.new(|_| Progress::default()),
                        }
                    })
                },
            )
        })
        .await
        .unwrap();
    settling.wait(cx, |_| 0).unwrap();
    (window, settling, counter)
}

async fn check_glide(
    cx: &mut TestAppContext,
    height: Pixels,
    frame_interval: Duration,
    limit: usize,
) {
    cx.update(|cx| cx.set_reduce_motion(false));
    let (window, settling, counter) = mount(cx, height).await;
    let grid = window.entity(cx).unwrap();
    let progress = grid.read_with(cx, |grid, _| grid.progress.clone());
    progress.update(cx, |progress, cx| progress.deliver(0.25, cx));
    settling.wait(cx, |_| 0).unwrap();
    counter.take();
    progress.update(cx, |progress, cx| progress.deliver(0.75, cx));
    settling.wait_with_frame_interval(cx, frame_interval, |_| 0).unwrap();
    let work = counter.take();
    WorkBudget::discrete("Glide to the next progress edge")
        .allow_draws(limit, "The progress edge moves for a quarter second")
        .check(&work)
        .unwrap();
    assert!(work.values().any(|window| window.draws > 1));
    progress.read_with(cx, |progress, cx| {
        let now = cx.background_executor().now();
        assert_eq!(progress.model.sample(now, false), Some(0.75));
        assert!(!progress.model.is_moving(now, false));
    });
}

#[gpui::test]
async fn flipped_resize(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (window, settling, counter) = mount(cx, px(45.)).await;
    let grid = window.entity(cx).unwrap();
    grid.read_with(cx, |grid, _| assert_eq!(*grid.reports.borrow(), [(3..8, 6)]));
    counter.take();
    let mut input = HarnessWindow::new(window.into(), cx);
    input.resize(size(px(160.), px(25.)));
    settling.wait(cx, |_| 0).unwrap();
    grid.read_with(cx, |grid, _| assert_eq!(*grid.reports.borrow(), [(3..8, 6), (6..8, 6)]));
    WorkBudget::discrete("Resize the flipped grid")
        .allow_draws(FLIPPED_RESIZE_DRAWS, "Resize updates the viewport")
        .check(&counter.take())
        .unwrap();
}

#[gpui::test]
async fn glide_at_60_hz(cx: &mut TestAppContext) {
    check_glide(cx, px(25.), Duration::from_nanos(16_666_667), GLIDE_AT_60_HZ_DRAWS).await;
}

#[gpui::test]
async fn glide_at_120_hz(cx: &mut TestAppContext) {
    check_glide(cx, px(45.), Duration::from_nanos(8_333_334), GLIDE_AT_120_HZ_DRAWS).await;
}
