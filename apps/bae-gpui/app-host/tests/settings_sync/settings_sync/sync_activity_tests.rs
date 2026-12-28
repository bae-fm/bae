use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui_app_host::component_window::dark_theme;
use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeActivityBar, BridgeActivityLine, BridgeActivityRing, BridgeError, BridgeErrorCategory,
    BridgeFastValue, BridgeFastValueChange, BridgeMetadataActivity, BridgeRingLine,
    BridgeSyncIndicator, BridgeTransferBatch, BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_services::SyncActivityStore;
use bae_gpui_bae_kit_store::{RingShare, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiProgressRing;
use bae_gpui_fake_core::{FakeSync, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

use crate::followed_stores::{follow_library, idle_sources, no_failure, stopped_sources, Followed};

/// The status and activity stores of a fake sync, after their first reads.
struct ActivityTest {
    fake: FakeSync,
    followed: Followed,
    activity: SyncActivityStore,
    failures: Rc<RefCell<Vec<BridgeError>>>,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
}

impl ActivityTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let test = Self::before_the_first_answers(cx);
        test.settle(cx);
        test
    }

    /// The stores of an open library, before their reads hand on a value.
    fn before_the_first_answers(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let fake = FakeSync::open(&line);
        let count = UnansweredCount::default();
        let failures = Rc::new(RefCell::new(Vec::new()));
        let failed = failures.clone();
        let (followed, settling, work) = cx.update(|cx| {
            let settling = Settling::install(cx, line.clone());
            let work = ViewWorkCounter::install(cx);
            let followed = follow_library(
                idle_sources(stopped_sources(), fake.sync_sources(), &line),
                &line,
                &count,
                no_failure,
                move |_, error| failed.borrow_mut().push(error.clone()),
                cx,
            );
            (followed, settling, work)
        });
        let activity = followed.stores.sync_activity.clone();
        Self { fake, followed, activity, failures, count, settling, work }
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn stop(self, cx: &TestAppContext) {
        cx.update(|cx| drop(self.followed.stop(cx)));
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        assert_eq!(*self.failures.borrow(), []);
    }

    /// Stops the stores and checks that the work since it was last taken drew nothing.
    fn finish(self, name: &'static str, cx: &TestAppContext) {
        let work = self.work.clone();
        self.stop(cx);
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&work.take())
            .unwrap();
    }
}

#[gpui::test]
fn uploading_line_and_bar_deliver_independently(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);

    let row_updates = Rc::new(RefCell::new(Vec::new()));
    let bar_value = Rc::new(Cell::new(None));
    let following = cx.update(|cx| {
        let uploading = row_updates.clone();
        cx.observe(test.activity.uploads(), move |_, _| uploading.borrow_mut().push("uploading"))
            .detach();
        let pinning = row_updates.clone();
        cx.observe(test.activity.pins(), move |_, _| pinning.borrow_mut().push("pinning")).detach();
        let moving = row_updates.clone();
        cx.observe(test.activity.moving_to_this_device(), move |_, _| {
            moving.borrow_mut().push("moving")
        })
        .detach();
        let bar = bar_value.clone();
        let (initial, following) =
            test.activity.bar(BridgeActivityLine::Uploads).follow(move |value, _| {
                bar.set(value.copied());
            });
        assert!(initial.is_none());
        following
    });

    test.fake.uploading.owe(Ok(Some(BridgeUploadQueueActivity {
        batch: BridgeTransferBatch { done: 1, total: 2 },
        wait: None,
        paused: false,
    })));
    test.settle(cx);
    assert_eq!(row_updates.take(), ["uploading"]);
    assert_eq!(bar_value.get(), None);

    test.fake
        .bars
        .owe(Ok(vec![BridgeFastValueChange { key: b"0".to_vec(), value: Some(share(0.5)) }]));
    test.settle(cx);
    assert!(row_updates.take().is_empty());
    assert_eq!(bar_value.get(), Some(0.5));

    drop(following);
    test.finish("Deliver an Activity transfer line and its keyed bar", cx);
}

#[gpui::test]
fn pulled_indicator_reaches_the_store(cx: &mut TestAppContext) {
    let test = ActivityTest::before_the_first_answers(cx);
    let ring = |cx: &TestAppContext| {
        test.activity.indicator().read_with(cx, |read, _| read.as_ref().unwrap().ring)
    };
    let indicator = |ring| BridgeSyncIndicator {
        ring,
        held: false,
        metadata_waiting: false,
        failure: None,
        full_disk: None,
    };
    assert!(test.activity.indicator().read_with(cx, |read, _| read.is_none()));
    test.settle(cx);

    test.fake.indicator.owe(Ok(indicator(Some(BridgeActivityRing::Turns))));
    test.settle(cx);
    assert_eq!(ring(cx), Some(BridgeActivityRing::Turns));
    test.fake.indicator.owe(Ok(indicator(None)));
    test.settle(cx);
    assert_eq!(ring(cx), None);

    test.finish("Deliver the sync indicator", cx);
}

#[gpui::test]
fn pulled_uploading_line_reaches_the_store(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);
    let total = |cx: &TestAppContext| {
        test.activity.uploads().read_with(cx, |read, _| Some(read.as_ref()?.batch.total))
    };
    assert_eq!(total(cx), None);

    test.fake.uploading.owe(Ok(Some(BridgeUploadQueueActivity {
        batch: BridgeTransferBatch { done: 0, total: 2 },
        wait: None,
        paused: false,
    })));
    test.settle(cx);
    assert_eq!(total(cx), Some(2));
    test.fake.uploading.owe(Ok(None));
    test.settle(cx);
    assert_eq!(total(cx), None);

    test.finish("Deliver and clear the Uploading line", cx);
}

#[gpui::test]
fn a_failed_line_read_shows_until_that_line_is_read_again(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    let shown = |cx: &TestAppContext| cx.read(|cx| test.activity.error(cx).cloned());

    test.fake.uploading.owe(Err(error.clone()));
    test.settle(cx);
    assert_eq!(shown(cx), Some(error.clone()));
    assert_eq!(test.failures.take(), std::slice::from_ref(&error));

    test.fake.pinning.owe(Ok(None));
    test.settle(cx);
    assert_eq!(shown(cx), Some(error));
    test.fake.uploading.owe(Ok(None));
    test.settle(cx);
    assert_eq!(shown(cx), None);

    test.finish("Show a transfer line's failed read", cx);
}

/// The button's ring follows the bar of the line it fills by, shows the Downloading metadata
/// line's share, and turns its arc while it has neither, as after a failed read of the bar.
#[gpui::test]
fn the_ring_shows_the_share_of_the_line_it_fills_by(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);
    let fills = |line| BridgeActivityRing::Fills { line };
    let share_of = |cx: &TestAppContext, ring| cx.read(|cx| test.activity.share(ring, cx));

    assert!(matches!(share_of(cx, BridgeActivityRing::Turns), RingShare::Turning));
    let metadata = fills(BridgeRingLine::DownloadingMetadata);
    assert!(matches!(share_of(cx, metadata), RingShare::Turning));
    cx.update(|cx| {
        let batch = BridgeTransferBatch { done: 3, total: 12 };
        let line = BridgeMetadataActivity { batch, share: 0.25, wait: None };
        test.activity.apply_metadata(Some(line), cx)
    });
    assert!(matches!(share_of(cx, metadata), RingShare::Fixed(share) if share == 0.25));

    let RingShare::Followed { source, turns_without_share: true } =
        share_of(cx, fills(BridgeRingLine::Uploading))
    else {
        panic!("the ring follows a transfer line's bar, and turns while it has no share")
    };
    assert!(source.is_same(&test.activity.bar(BridgeActivityLine::Uploads)));

    let ring = cx.update(|cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
        let ring = cx.new(|cx| GpuiProgressRing::new(theme, cx));
        let share = test.activity.share(fills(BridgeRingLine::Uploading), cx);
        ring.update(cx, |ring, cx| ring.show(share, cx));
        ring
    });
    let turns = |cx: &TestAppContext| ring.read_with(cx, |ring, _| ring.turns());
    let push =
        |value| test.fake.bars.owe(Ok(vec![BridgeFastValueChange { key: b"0".to_vec(), value }]));
    assert!(turns(cx));
    push(Some(share(0.5)));
    test.settle(cx);
    assert!(!turns(cx));
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    push(Some(BridgeFastValue::ActivityBar {
        bar: BridgeActivityBar::Failed { error: error.clone() },
    }));
    test.settle(cx);
    assert!(turns(cx));
    assert_eq!(test.failures.take(), [error]);

    let syncing = fills(BridgeRingLine::SyncingChanges);
    let RingShare::Followed { source, turns_without_share: true } = share_of(cx, syncing) else {
        panic!("the ring follows the Syncing changes bar, and turns while it has no share")
    };
    assert!(source.is_same(&test.activity.bar(BridgeActivityLine::SyncingChanges)));

    drop(ring);
    test.finish("Show the ring's share", cx);
}

/// A line's bar with `fraction` of its batch done.
fn share(fraction: f64) -> BridgeFastValue {
    BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Share { fraction } }
}

/// One line's bar as the stream pushes it, under the line's number as decimal text.
fn bar_change(key: &[u8], value: BridgeFastValue) -> BridgeFastValueChange {
    BridgeFastValueChange { key: key.to_vec(), value: Some(value) }
}

/// A line's bar whose latest read failed with `error`.
fn failed(error: &BridgeError) -> BridgeFastValue {
    BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Failed { error: error.clone() } }
}

#[gpui::test]
fn an_uncounted_bar_is_read_and_holds_no_share(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    let push = |value| test.fake.bars.owe(Ok(vec![bar_change(b"3", value)]));
    let failed_read = |cx: &TestAppContext| cx.read(|cx| test.activity.syncing_bar_failed(cx));
    let shown = Rc::new(Cell::new(None));
    let following = cx.update(|_| {
        let bar = shown.clone();
        let (initial, following) =
            test.activity.bar(BridgeActivityLine::SyncingChanges).follow(move |value, _| {
                bar.set(value.copied());
            });
        shown.set(initial);
        following
    });
    push(share(0.3));
    test.settle(cx);
    assert_eq!(shown.get(), Some(0.3));
    // Straight after a share, so the uncounted bar is what takes the share away.
    push(BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Uncounted });
    test.settle(cx);
    assert_eq!(shown.get(), None);

    push(failed(&error));
    test.settle(cx);
    assert!(failed_read(cx));
    assert_eq!(test.failures.take(), [error]);

    push(BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Uncounted });
    test.settle(cx);
    assert!(!failed_read(cx));
    assert_eq!(cx.read(|cx| test.activity.error(cx).cloned()), None);
    drop(following);

    test.finish("Read a Syncing changes bar with nothing counted", cx);
}

#[gpui::test]
fn a_lines_failed_bar_read_shows_until_that_line_is_read_again(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    let shown = |cx: &TestAppContext| cx.read(|cx| test.activity.error(cx).cloned());
    let push = |changes: Vec<BridgeFastValueChange>| {
        test.fake.bars.owe(Ok(changes));
        test.settle(cx);
    };
    // The Moving to this device line has no value.
    push(vec![bar_change(b"0", share(0.1)), bar_change(b"1", share(0.2))]);
    let pins = Rc::new(Cell::new(None));
    let following = cx.update(|_| {
        let bar = pins.clone();
        let (initial, following) =
            test.activity.bar(BridgeActivityLine::Pins).follow(move |value, _| {
                bar.set(value.copied());
            });
        pins.set(initial);
        following
    });

    push(vec![bar_change(b"1", failed(&error))]);
    assert_eq!(pins.get(), None);
    assert_eq!(shown(cx), Some(error.clone()));
    assert_eq!(test.failures.take(), std::slice::from_ref(&error));

    push(vec![bar_change(b"0", share(0.5))]);
    assert_eq!(shown(cx), Some(error));
    push(vec![bar_change(b"1", share(0.2))]);
    assert_eq!(shown(cx), None);
    drop(following);

    test.finish("Show one line's failed bar read", cx);
}

#[gpui::test]
fn one_lines_new_bar_leaves_another_lines_failure_listed(cx: &mut TestAppContext) {
    let test = ActivityTest::new(cx);
    let uploads = BridgeError::diagnostic(BridgeErrorCategory::Database, "no uploads");
    let pins = BridgeError::diagnostic(BridgeErrorCategory::Database, "no pins");
    let shown = |cx: &TestAppContext| cx.read(|cx| test.activity.error(cx).cloned());
    let push = |changes: Vec<BridgeFastValueChange>| {
        test.fake.bars.owe(Ok(changes));
        test.settle(cx);
    };

    push(vec![bar_change(b"0", failed(&uploads)), bar_change(b"1", failed(&pins))]);
    assert_eq!(test.failures.take(), [uploads.clone(), pins]);
    push(vec![bar_change(b"1", share(0.2))]);
    assert_eq!(shown(cx), Some(uploads));
    push(vec![bar_change(b"0", share(0.3))]);
    assert_eq!(shown(cx), None);

    test.finish("Keep one line's failed bar read when another line reads", cx);
}

struct ActivityBars {
    bars: [gpui::Entity<crate::progress::Progress>; 3],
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
    use crate::progress::Progress;
    use gpui::{point, px, size, AppContext, Bounds, WindowBounds, WindowOptions};
    use std::any::type_name;

    cx.update(|cx| cx.set_reduce_motion(false));
    let test = ActivityTest::new(cx);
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
        test.activity
            .bar(BridgeActivityLine::Uploads)
            .follow(move |value, cx| {
                upload.update(cx, |leaf, cx| leaf.present(value.map(|value| *value as f32), cx));
            })
            .1
    });

    let publish = |fraction| {
        test.fake.bars.owe(Ok(vec![BridgeFastValueChange {
            key: b"0".to_vec(),
            value: Some(share(fraction)),
        }]));
    };
    publish(0.25);
    test.settle(cx);
    test.work.take();
    publish(0.75);
    test.settling.wait_with_frame_interval(cx, frame, |_| test.count.value()).unwrap();
    let work = test.work.take();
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
    test.stop(cx);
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
