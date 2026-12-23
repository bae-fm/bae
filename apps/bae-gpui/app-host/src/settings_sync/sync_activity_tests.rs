use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    BridgeActivityLine, BridgeFastValue, BridgeFastValueChange, BridgeSyncIndicator,
    BridgeTransferBatch, BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBugReporter, FakeSync, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

#[gpui::test]
fn uploading_line_and_bar_deliver_independently(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeSync::open(&line);
    let count = UnansweredCount::default();
    let (mut status, activity, settling, work) = cx.update(|cx| {
        let settling = Settling::install(cx, line);
        let work = ViewWorkCounter::install(cx);
        let (status, activity) = fake.subscriptions().start(
            &count,
            Arc::new(FakeBugReporter::default()),
            |error| panic!("{error}"),
            cx,
        );
        (status, activity, settling, work)
    });
    settling.wait(cx, |_| count.value()).unwrap();

    let row_updates = Rc::new(RefCell::new(Vec::new()));
    let bar_value = Rc::new(Cell::new(None));
    let following = cx.update(|cx| {
        let uploading = row_updates.clone();
        cx.observe(activity.uploading(), move |_, _| uploading.borrow_mut().push("uploading"))
            .detach();
        let pinning = row_updates.clone();
        cx.observe(activity.pinning(), move |_, _| pinning.borrow_mut().push("pinning")).detach();
        let moving = row_updates.clone();
        cx.observe(activity.moving(), move |_, _| moving.borrow_mut().push("moving")).detach();
        let bar = bar_value.clone();
        let (initial, following) =
            activity.bar(BridgeActivityLine::Uploads).follow(move |value, _| {
                bar.set(value.copied());
            });
        assert!(initial.is_none());
        following
    });

    fake.uploading.owe(Ok(Some(BridgeUploadQueueActivity {
        batch: BridgeTransferBatch { done: 1, total: 2 },
        wait: None,
    })));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(row_updates.take(), ["uploading"]);
    assert_eq!(bar_value.get(), None);

    fake.bars.owe(Ok(vec![BridgeFastValueChange {
        key: b"0".to_vec(),
        value: Some(BridgeFastValue::BatchShare { fraction: 0.5 }),
    }]));
    settling.wait(cx, |_| count.value()).unwrap();
    assert!(row_updates.take().is_empty());
    assert_eq!(bar_value.get(), Some(0.5));

    drop(following);
    drop(status.stop());
    drop(activity.stop());
    settling.wait(cx, |_| count.value()).unwrap();
    WorkBudget::discrete("Deliver an Activity transfer line and its keyed bar")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn each_pulled_indicator_reaches_the_store(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeSync::open(&line);
    let count = UnansweredCount::default();
    let (mut status, activity, settling, work) = cx.update(|cx| {
        let settling = Settling::install(cx, line);
        let work = ViewWorkCounter::install(cx);
        let (status, activity) = fake.subscriptions().start(
            &count,
            Arc::new(FakeBugReporter::default()),
            |error| panic!("{error}"),
            cx,
        );
        (status, activity, settling, work)
    });
    settling.wait(cx, |_| count.value()).unwrap();
    let moving = |cx: &TestAppContext| {
        activity.indicator().read_with(cx, |read, _| read.value().unwrap().moving)
    };
    let indicator = |moving| BridgeSyncIndicator { moving, held: false, failure: None };

    fake.indicator.owe(Ok(indicator(true)));
    settling.wait(cx, |_| count.value()).unwrap();
    assert!(moving(cx));
    fake.indicator.owe(Ok(indicator(false)));
    settling.wait(cx, |_| count.value()).unwrap();
    assert!(!moving(cx));

    drop(status.stop());
    drop(activity.stop());
    settling.wait(cx, |_| count.value()).unwrap();
    WorkBudget::discrete("Deliver the sync indicator")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn no_uploading_line_clears_the_last_one(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeSync::open(&line);
    let count = UnansweredCount::default();
    let (mut status, activity, settling, work) = cx.update(|cx| {
        let settling = Settling::install(cx, line);
        let work = ViewWorkCounter::install(cx);
        let (status, activity) = fake.subscriptions().start(
            &count,
            Arc::new(FakeBugReporter::default()),
            |error| panic!("{error}"),
            cx,
        );
        (status, activity, settling, work)
    });
    settling.wait(cx, |_| count.value()).unwrap();
    let total = |cx: &TestAppContext| {
        activity
            .uploading()
            .read_with(cx, |read, _| Some(read.value().unwrap().as_ref()?.batch.total))
    };

    fake.uploading.owe(Ok(Some(BridgeUploadQueueActivity {
        batch: BridgeTransferBatch { done: 0, total: 2 },
        wait: None,
    })));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(total(cx), Some(2));
    fake.uploading.owe(Ok(None));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(total(cx), None);

    drop(status.stop());
    drop(activity.stop());
    settling.wait(cx, |_| count.value()).unwrap();
    WorkBudget::discrete("Deliver and clear the Uploading line")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

struct ActivityBars {
    bars: [gpui::Entity<crate::screen_reads::Progress>; 3],
}

impl gpui::Render for ActivityBars {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{div, px, ParentElement, StyleRefinement, Styled};

        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div().flex().flex_col().children(self.bars.iter().map(|bar| {
                div().h(px(20.)).relative().child(bar.clone().cached(StyleRefinement::default()))
            })),
            cx,
        )
    }
}

async fn check_activity_glide(
    frame: std::time::Duration,
    budget: WorkBudget,
    cx: &mut TestAppContext,
) {
    use crate::screen_reads::Progress;
    use gpui::{point, px, size, AppContext, Bounds, WindowBounds, WindowOptions};
    use std::any::type_name;

    let line = OwedAnswers::default();
    let fake = FakeSync::open(&line);
    let count = UnansweredCount::default();
    let (mut status, activity, settling, counter) = cx.update(|cx| {
        cx.set_reduce_motion(false);
        let settling = Settling::install(cx, line);
        let work = ViewWorkCounter::install(cx);
        let (status, activity) = fake.subscriptions().start(
            &count,
            Arc::new(FakeBugReporter::default()),
            |error| panic!("{error}"),
            cx,
        );
        (status, activity, settling, work)
    });
    let window = cx
        .update(|cx| {
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(160.), px(100.)),
                    ))),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|cx| ActivityBars {
                        bars: std::array::from_fn(|_| cx.new(|_| Progress::default())),
                    })
                },
            )
        })
        .await
        .unwrap();
    let root = window.entity(cx).unwrap();
    let upload = root.read_with(cx, |root, _| root.bars[0].clone());
    let follow = cx.update(|_| {
        activity
            .bar(BridgeActivityLine::Uploads)
            .follow(move |value, cx| {
                upload.update(cx, |leaf, cx| leaf.present(value.map(|value| *value as f32), cx));
            })
            .1
    });

    let publish = |fraction| {
        fake.bars.owe(Ok(vec![BridgeFastValueChange {
            key: b"0".to_vec(),
            value: Some(BridgeFastValue::BatchShare { fraction }),
        }]));
    };
    publish(0.25);
    settling.wait(cx, |_| count.value()).unwrap();
    counter.take();
    publish(0.75);
    settling.wait_with_frame_interval(cx, frame, |_| count.value()).unwrap();
    let work = counter.take();
    budget.check(&work).unwrap();

    root.read_with(cx, |root, cx| {
        let ids = root.bars.each_ref().map(|bar| bar.entity_id());
        let renders = |id| {
            work.values()
                .filter_map(|window| window.renders.get(type_name::<Progress>()))
                .filter_map(|views| views.get(&id))
                .sum::<usize>()
        };
        assert!(renders(ids[0]) > 1);
        assert_eq!(renders(ids[1]), 0);
        assert_eq!(renders(ids[2]), 0);
        assert_eq!(
            root.bars[0].read(cx).model().unwrap().sample(cx.background_executor().now(), false),
            Some(0.75),
        );
    });
    drop(follow);
    drop(status.stop());
    drop(activity.stop());
    settling.wait(cx, |_| count.value()).unwrap();
}

#[gpui::test]
async fn activity_bar_glides_at_60_hz(cx: &mut TestAppContext) {
    check_activity_glide(
        std::time::Duration::from_nanos(16_666_667),
        bae_gpui_work_budgets::activity_bar_glide_at_60_hz(),
        cx,
    )
    .await;
}

#[gpui::test]
async fn activity_bar_glides_at_120_hz(cx: &mut TestAppContext) {
    check_activity_glide(
        std::time::Duration::from_nanos(8_333_334),
        bae_gpui_work_budgets::activity_bar_glide_at_120_hz(),
        cx,
    )
    .await;
}
