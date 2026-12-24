use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::BridgeCountdown;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, CountdownTimeline};
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn wakes_once_per_changed_second_and_stops_at_zero(cx: &mut TestAppContext) {
    let (settling, work) = cx
        .update(|cx| (Settling::install(cx, OwedAnswers::default()), ViewWorkCounter::install(cx)));
    let now = SystemTime::UNIX_EPOCH;
    let timeline = cx.new(|cx| {
        CountdownTimeline::new(
            BridgeCountdown {
                key: "core.duration.seconds".into(),
                until: now + Duration::from_millis(2250),
            },
            now,
            cx,
        )
    });
    let updates = Rc::new(RefCell::new(Vec::new()));
    cx.update(|cx| {
        let updates = updates.clone();
        cx.observe(&timeline, move |timeline, cx| {
            updates.borrow_mut().push(timeline.read(cx).seconds())
        })
        .detach();
    });
    timeline.read_with(cx, |timeline, _| assert_eq!(timeline.seconds(), 3));
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(*updates.borrow(), [2, 1, 0]);
    cx.executor().advance_clock(Duration::from_secs(1));
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(*updates.borrow(), [2, 1, 0]);
    WorkBudget::discrete("Tick the countdown to zero without opening a window")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}
