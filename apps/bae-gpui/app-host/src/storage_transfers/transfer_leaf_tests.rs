use std::{any::type_name, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{OutboxStore, UnansweredCount, ValueFollowing};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeOutbox, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{
    WorkBudget, REUSED_FILE_SLOT_GLIDE_AT_120_HZ_DRAWS, REUSED_FILE_SLOT_GLIDE_AT_60_HZ_DRAWS,
};
use gpui::{
    div, point, px, size, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, TestAppContext, Window, WindowBounds, WindowOptions,
};

use crate::screen_reads::Progress;

struct FileSlot {
    leaf: Entity<Progress>,
    other_row: Entity<Progress>,
    following: Option<ValueFollowing<f64>>,
}

impl FileSlot {
    fn show(&mut self, key: &str, store: &Entity<OutboxStore>, cx: &mut Context<Self>) {
        self.following = None;
        let leaf = self.leaf.downgrade();
        let (shown, following) = store.read(cx).file_share(key).follow(move |value, cx| {
            drop(leaf.update(cx, |leaf, cx| leaf.present(value.map(|value| *value as f32), cx)));
        });
        self.leaf.update(cx, |leaf, cx| {
            leaf.present(None, cx);
            leaf.present(shown.map(|value| value as f32), cx);
        });
        self.following = Some(following);
    }
}

impl Render for FileSlot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w(px(100.))
                        .h(px(20.))
                        .relative()
                        .child(self.leaf.clone().cached(StyleRefinement::default())),
                )
                .child(
                    div()
                        .w(px(100.))
                        .h(px(20.))
                        .relative()
                        .child(self.other_row.clone().cached(StyleRefinement::default())),
                ),
            cx,
        )
    }
}

async fn check_reused_slot(frame: Duration, draw_limit: usize, cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let fake = FakeOutbox::new(&line);
    let (settling, counter) = cx.update(|cx| {
        cx.set_reduce_motion(false);
        (Settling::install(cx, line), ViewWorkCounter::install(cx))
    });
    let count = UnansweredCount::default();
    let paused = fake.subscribe_uploads_paused();
    let file_feed = fake.feeds.files.clone();
    let publish = |key: &[u8], fraction| {
        file_feed.owe(Ok(vec![BridgeTransfersFastValueChange {
            key: key.to_vec(),
            value: Some(BridgeTransfersFastValue::FileShare { fraction }),
        }]))
    };
    let store = cx.new(|cx| {
        OutboxStore::new(
            false,
            fake.feeds,
            paused,
            &count,
            Arc::new(RecordingBugReporter::default()),
            |error| panic!("{error}"),
            cx,
        )
    });
    fake.pause.owe(Ok(false));
    publish(b"previous-file", 0.25);
    publish(b"visible-file", 0.25);

    let window = cx
        .update(|cx| {
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(160.), px(60.)),
                    ))),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|cx| FileSlot {
                        leaf: cx.new(|_| Progress::default()),
                        other_row: cx.new(|_| Progress::default()),
                        following: None,
                    })
                },
            )
        })
        .await
        .unwrap();
    settling.wait(cx, |_| count.value()).unwrap();
    let slot = window.entity(cx).unwrap();
    slot.update(cx, |slot, cx| slot.show("previous-file", &store, cx));
    settling.wait(cx, |_| count.value()).unwrap();
    counter.take();
    slot.update(cx, |slot, cx| slot.show("visible-file", &store, cx));
    settling.wait(cx, |_| count.value()).unwrap();
    WorkBudget::discrete("Reuse one file's visible slot")
        .allow_draws(1, "Rebinding presents the new file")
        .check(&counter.take())
        .unwrap();

    publish(b"previous-file", 0.75);
    settling.wait(cx, |_| count.value()).unwrap();
    WorkBudget::discrete("Deliver progress for the file that left the slot")
        .allow_draws(0, "The slot follows the visible file")
        .check(&counter.take())
        .unwrap();

    publish(b"visible-file", 0.75);
    settling.wait_with_frame_interval(cx, frame, |_| count.value()).unwrap();
    let work = counter.take();
    WorkBudget::discrete("Glide the visible file's progress")
        .allow_draws(draw_limit, "A quarter-second glide includes its endpoints")
        .check(&work)
        .unwrap();
    slot.read_with(cx, |slot, cx| {
        let leaf = slot.leaf.entity_id();
        let other = slot.other_row.entity_id();
        assert!(work.values().any(|window| window
            .renders
            .get(type_name::<Progress>())
            .is_some_and(|views| views.get(&leaf).is_some_and(|draws| *draws > 1))));
        assert!(work
            .values()
            .all(|window| !window.renders.values().any(|views| views.contains_key(&other))));
        assert_eq!(
            slot.leaf.read(cx).model().unwrap().sample(cx.background_executor().now(), false),
            Some(0.75)
        );
    });
}

#[gpui::test]
async fn reused_file_slot_glides_at_60_hz(cx: &mut TestAppContext) {
    check_reused_slot(Duration::from_nanos(16_666_667), REUSED_FILE_SLOT_GLIDE_AT_60_HZ_DRAWS, cx)
        .await;
}

#[gpui::test]
async fn reused_file_slot_glides_at_120_hz(cx: &mut TestAppContext) {
    check_reused_slot(Duration::from_nanos(8_333_334), REUSED_FILE_SLOT_GLIDE_AT_120_HZ_DRAWS, cx)
        .await;
}
