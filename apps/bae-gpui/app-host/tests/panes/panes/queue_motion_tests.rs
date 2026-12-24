//! The rows around a removed row close its place.

use std::time::Duration;

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeQueueEntry};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    point, px, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
};

use super::queue_window::{entries, entry, renders, QueueWindow};

/// Turn motion on, hold core's answer to a removal, and press Remove on item
/// `index` without letting go, which draws apart from the motion that the release
/// starts. Gives where the pointer is.
fn press_remove(queue: &mut QueueWindow, index: usize) -> Point<Pixels> {
    queue.window.app.cx.update(|cx| cx.set_reduce_motion(false));
    queue.window.app.host.line.hold("remove_entry");
    queue.point_at(index);
    let at = queue.button("Remove from queue").expect("the row under the pointer has Remove");
    queue.window.input.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    queue.settle();
    at
}

/// Up next's entries 1 to 16, more than the window shows.
fn sixteen() -> Vec<BridgeQueueEntry> {
    (1..=16).map(|number| entry(&number.to_string())).collect()
}

/// Turn the wheel over item `index` `times` times, `distance` down the queue
/// each time.
fn scroll(queue: &mut QueueWindow, index: usize, distance: Pixels, times: usize) {
    let position = queue.row(index).center();
    for _ in 0..times {
        queue.window.input.visual.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), -distance)),
            ..Default::default()
        });
        queue.settle();
    }
}

/// Remove the middle one of three entries with motion on, at one frame each
/// `interval`, and hold the draws to `draws`.
async fn remove_moving(interval: Duration, draws: usize) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), None).await;
    let [above, removed, under] = [1, 2, 3].map(|index| queue.row(index).top());
    let at = press_remove(&mut queue, 2);
    let mut released = [None; 2];
    let work = queue.window.app.counted(
        WorkBudget::discrete("Move the rows under a removed row").allow_draws(
            draws,
            "the release, and one draw for each frame on which the rows reach a new pixel",
        ),
        |app| {
            let pointer = &mut queue.window.input.visual;
            pointer.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            released = ["queue-row-1", "queue-row-3"]
                .map(|row| pointer.debug_bounds(row).map(|bounds| bounds.top()));
            app.settle_frames(interval).unwrap();
        },
    );
    // The row under the removed one has not moved at the release.
    assert_eq!(released, [Some(above), Some(under)]);
    assert_eq!(work.values().map(|window| window.draws).sum::<usize>(), draws);
    assert_eq!([queue.row(1).top(), queue.row(3).top()], [above, removed]);
    // The row at rest renders for the release, and the row that moves renders in
    // each draw.
    let mut rendered = renders(&work, "QueueEntryRow");
    rendered.sort_unstable();
    assert_eq!(rendered, [1, draws]);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}

#[gpui::test]
async fn a_removed_rows_place_closes_over_200_ms_at_60_hz(_cx: &mut TestAppContext) {
    remove_moving(Duration::from_nanos(16_666_667), 9).await;
}

#[gpui::test]
async fn a_removed_rows_place_closes_over_200_ms_at_120_hz(_cx: &mut TestAppContext) {
    // Near its end the ease-out moves the rows less than a pixel in a frame, so
    // some frames draw nothing.
    remove_moving(Duration::from_nanos(8_333_334), 14).await;
}

#[gpui::test]
async fn at_the_queues_end_the_rows_above_a_removed_row_move_down(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(sixteen(), None).await;
    // The list reaches no further than the rows it has measured, which is one row
    // past the viewport, so it takes a scroll for each row under it.
    scroll(&mut queue, 5, px(2_000.), 8);
    let [above, removed, under, last] = [10, 11, 12, 16].map(|index| queue.row(index).top());
    let at = press_remove(&mut queue, 11);
    let pointer = &mut queue.window.input.visual;
    pointer.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    let released = ["queue-row-10", "queue-row-12"]
        .map(|row| pointer.debug_bounds(row).map(|bounds| bounds.top()));
    assert_eq!(released, [Some(above), Some(under)]);
    queue.settle();
    assert_eq!([queue.row(10).top(), queue.row(16).top()], [removed, last]);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}

#[gpui::test]
async fn a_removed_row_that_comes_back_ends_the_motion(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), None).await;
    let places = [1, 2, 3].map(|index| queue.row(index).top());
    let at = press_remove(&mut queue, 2);
    let line = queue.window.app.host.line.clone();
    queue.window.app.counted(
        WorkBudget::discrete("Remove a row that comes back").allow_draws(
            3,
            "the release, core's answer, and the hover going back to the row that is back",
        ),
        |_| {
            let pointer = &mut queue.window.input.visual;
            pointer.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            // The write returns while core's lane still has the entry.
            line.release("remove_entry");
        },
    );
    assert_eq!([1, 2, 3].map(|index| queue.row(index).top()), places);
    queue.finish();
}

#[gpui::test]
async fn a_refused_removal_of_the_top_row_ends_the_motion(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(sixteen(), None, |fake| {
        fake.queue_edit = Some(Err(BridgeError::Diagnostic {
            category: BridgeErrorCategory::Database,
            detail: "Test removal refusal".into(),
        }));
    })
    .await;
    // Three rows down the queue, item 3's row is part of the way past the top of
    // the list.
    scroll(&mut queue, 5, px(53.), 3);
    let places = [3, 4, 5].map(|index| queue.row(index).top());
    let at = press_remove(&mut queue, 3);
    let pointer = &mut queue.window.input.visual;
    pointer.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    // Off the queue, so that no hover has the table look at its rows again.
    pointer.simulate_mouse_move(point(px(-10.), px(-10.)), None, Modifiers::none());
    // Hand on the refusal before any frame of the motion.
    let line = queue.window.app.host.line.clone();
    line.release("remove_entry");
    assert!(line.hand_on_next());
    queue.window.app.cx.run_until_parked();
    assert_eq!([3, 4, 5].map(|index| queue.row(index).top()), places);
    queue.settle();
    assert!(queue.window.shown_error(&queue.alert).is_some());
    queue.finish();
}

#[gpui::test]
async fn reduced_motion_shows_the_end_at_once(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), None).await;
    queue.window.app.host.line.hold("remove_entry");
    let removed = queue.row(1).top();
    queue.point_at(1);
    queue.press("Remove from queue");
    assert_eq!(queue.row(2).top(), removed);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}
