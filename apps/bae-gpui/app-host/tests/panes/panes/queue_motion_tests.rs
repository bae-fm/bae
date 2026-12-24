//! The rows under a removed row move up.

use std::time::Duration;

use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, MouseButton, TestAppContext};

use super::queue_window::{entries, QueueWindow};

/// Remove the first of three entries with motion on, at one frame each
/// `interval`, and hold the draws to `draws`.
async fn remove_moving(interval: Duration, draws: usize) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), None).await;
    queue.window.app.cx.update(|cx| cx.set_reduce_motion(false));
    queue.window.app.host.line.hold("remove_entry");
    queue.point_at(1);
    let at = queue.button("Remove from queue").expect("the row under the pointer has Remove");
    // Once removed, the first entry's item draws nothing, and the second
    // entry's row, item 2, moves up into its place.
    let resting = queue.row(1).top();
    // The press draws apart from the motion, which the release starts.
    let pointer = &mut queue.window.input.visual;
    pointer.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    queue.settle();
    let mut moving = false;
    let work = queue.window.app.counted(
        WorkBudget::discrete("Move the rows under a removed row")
            .allow_draws(draws, "one draw for each frame of 200 ms"),
        |app| {
            let pointer = &mut queue.window.input.visual;
            pointer.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            let row = pointer.debug_bounds("queue-row-2");
            // The row under the removed one has not moved yet.
            moving = row.is_some_and(|row| row.top() > resting);
            app.settle_frames(interval).unwrap();
        },
    );
    assert!(moving);
    assert_eq!(work.values().map(|window| window.draws).sum::<usize>(), draws);
    assert_eq!(queue.row(2).top(), resting);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}

#[gpui::test]
async fn rows_move_up_over_200_ms_at_60_hz(_cx: &mut TestAppContext) {
    remove_moving(Duration::from_nanos(16_666_667), 13).await;
}

#[gpui::test]
async fn rows_move_up_over_200_ms_at_120_hz(_cx: &mut TestAppContext) {
    remove_moving(Duration::from_nanos(8_333_334), 25).await;
}

#[gpui::test]
async fn reduced_motion_shows_the_end_at_once(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), None).await;
    queue.window.app.host.line.hold("remove_entry");
    let resting = queue.row(1).top();
    queue.point_at(1);
    queue.press("Remove from queue");
    assert_eq!(queue.row(2).top(), resting);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}
