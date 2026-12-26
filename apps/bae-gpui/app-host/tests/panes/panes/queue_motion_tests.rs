//! The queue's rows move on the spring when they change, and fade as they leave
//! and come.

use bae_gpui_bae_kit::{
    motion_frame_checks, BridgeError, BridgeErrorCategory, BridgeFrame, BridgeQueuePart,
    BridgeSpring,
};
use bae_gpui_test_support::shares;
use gpui::{
    point, px, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
};

use super::queue_window::{all_covered, QueueWindow};

/// How tall an entry's row is.
const ROW: f64 = 53.;

/// The queue with `up_next` in Up next and `upcoming` as the context's tracks,
/// with its covers decoded and motion on.
async fn open_with_context(
    up_next: impl IntoIterator<Item = u32>,
    upcoming: Option<std::ops::RangeInclusive<u32>>,
) -> QueueWindow {
    let mut queue = QueueWindow::open(all_covered(up_next), upcoming.map(all_covered)).await;
    queue.decode_covers();
    queue.allow_motion();
    queue
}

/// [`open_with_context`] with no context.
async fn open(up_next: impl IntoIterator<Item = u32>) -> QueueWindow {
    open_with_context(up_next, None).await
}

/// Press Remove from queue on item `index` and let go, with core's answer held
/// and no wait for what moves. Gives the frame before the release and where the
/// pointer is.
fn remove(queue: &mut QueueWindow, index: usize) -> (BridgeFrame, Point<Pixels>) {
    queue.window.app.host.line.hold("remove_entry");
    queue.point_at(index);
    let at = queue.button("Remove from queue").expect("the row under the pointer has Remove");
    queue.window.input.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    queue.settle();
    let before = queue.frame();
    queue.window.input.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    (before, at)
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

/// Core's answers to the calls that are held, and the queue at rest.
fn finish(mut queue: QueueWindow, held: &'static str) {
    queue.window.app.host.line.release(held);
    queue.settle();
    queue.finish();
}

fn top(frame: &BridgeFrame, row: &str) -> f64 {
    let drawn = frame.items.get(row);
    drawn.unwrap_or_else(|| panic!("row {row} is not drawn among {:?}", frame.items)).rect.top
}

#[track_caller]
fn holds(problems: Vec<String>) {
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Check that `frames` take each row of `before` that `after` keeps to its place
/// there on the rows' spring.
#[track_caller]
fn follows(frames: &[BridgeFrame], before: &BridgeFrame, after: &BridgeFrame) {
    assert!(frames.len() > 1, "the change moves no row");
    let shares = shares(BridgeSpring::Rows, frames.len());
    holds(motion_frame_checks::items_follow_path(frames, before, after, &shares));
    holds(motion_frame_checks::rest_moves_nothing(frames));
    holds(motion_frame_checks::scroll_inside_content(frames));
}

/// How opaque `row` paints in each frame that paints it, each of them with the
/// row where `at` has it.
#[track_caller]
fn fades_in_place(frames: &[BridgeFrame], row: &str, at: &BridgeFrame) -> Vec<f64> {
    let painted = frames.iter().filter_map(|frame| frame.items.get(row));
    painted
        .map(|item| {
            assert!(item.rect.distance(at.items[row].rect) <= 0.5, "{row} moves as it fades");
            item.opacity
        })
        .collect()
}

#[gpui::test]
async fn a_removal_closes_the_rows_up_on_the_spring(_cx: &mut TestAppContext) {
    let mut queue = open(1..=4).await;
    let (before, _) = remove(&mut queue, 2);
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    assert_eq!([top(&after, "3"), top(&after, "4")], [top(&before, "2"), top(&before, "3")]);
    follows(&frames, &before, &after);
    finish(queue, "remove_entry");
}

#[gpui::test]
async fn a_removal_at_the_queues_end_moves_the_rows_above_down(_cx: &mut TestAppContext) {
    let mut queue = open(1..=16).await;
    // The list reaches no further than the rows it has measured, which is one row
    // past the viewport, so it takes a scroll for each row under it.
    scroll(&mut queue, 5, px(2_000.), 8);
    let (before, _) = remove(&mut queue, 11);
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    assert_eq!(top(&after, "10"), top(&before, "10") + ROW);
    assert_eq!(top(&after, "16"), top(&before, "16"));
    follows(&frames, &before, &after);
    finish(queue, "remove_entry");
}

#[gpui::test]
async fn a_removed_row_fades_out_in_its_place(_cx: &mut TestAppContext) {
    let mut queue = open(1..=3).await;
    let (before, _) = remove(&mut queue, 2);
    let frames = queue.frames();
    let opacities = fades_in_place(&frames, "2", &before);
    assert!(opacities.len() > 4, "the row fades over frames, not {opacities:?}");
    assert!(opacities[0] < 1. && opacities.is_sorted_by(|a, b| a >= b), "{opacities:?}");
    assert!(!frames.last().expect("the rows move").items.contains_key("2"));
    finish(queue, "remove_entry");
}

#[gpui::test]
async fn a_second_removal_adds_to_the_first(_cx: &mut TestAppContext) {
    let mut queue = open(1..=5).await;
    let (before, at) = remove(&mut queue, 2);
    // Long enough for the next row's Remove to come under the pointer, which
    // has not moved.
    let first = 8;
    for _ in 0..first {
        assert!(queue.next_frame());
    }
    let mid = queue.frame();
    queue.window.input.visual.simulate_click(at, Modifiers::none());
    let second = queue.frame();
    for row in ["4", "5"] {
        assert!((top(&second, row) - top(&mid, row)).abs() <= 0.5, "{row} jumps");
    }
    let frames = queue.frames();
    let spring = shares(BridgeSpring::Rows, frames.len() + first);
    for (frame, shown) in frames.iter().enumerate() {
        let left = (1. - spring[frame + first]) + (1. - spring[frame]);
        for row in ["4", "5"] {
            let due = top(&before, row) - 2. * ROW + ROW * left;
            let off = (top(shown, row) - due).abs();
            assert!(off <= 1.5, "frame {frame}: {row} stands {off} off the two springs");
        }
    }
    holds(motion_frame_checks::rest_moves_nothing(&frames));
    finish(queue, "remove_entry");
}

#[gpui::test]
async fn a_refused_removal_fades_the_row_in(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(all_covered(1..=3), None, |fake| {
        fake.queue_edit = Some(Err(BridgeError::Diagnostic {
            category: BridgeErrorCategory::Database,
            detail: "Test removal refusal".into(),
        }));
    })
    .await;
    queue.decode_covers();
    queue.allow_motion();
    let (before, _) = remove(&mut queue, 2);
    // Off the queue, so that no hover has the table look at its rows again.
    let away = point(px(-10.), px(-10.));
    queue.window.input.visual.simulate_mouse_move(away, None, Modifiers::none());
    for _ in 0..4 {
        assert!(queue.next_frame());
    }
    let shown = queue.frame().items["2"].opacity;
    assert!(shown > 0. && shown < 1., "the row is part of the way out, at {shown}");
    let line = queue.window.app.host.line.clone();
    line.release("remove_entry");
    assert!(line.hand_on_next());
    queue.window.app.cx.run_until_parked();
    let back = queue.frame().items["2"].opacity;
    assert!((back - shown).abs() <= 0.02, "the row goes on from {shown}, not from {back}");
    let frames = queue.frames();
    let opacities: Vec<_> = frames.iter().map(|frame| frame.items["2"].opacity).collect();
    assert!(opacities.is_sorted_by(|a, b| a <= b), "{opacities:?}");
    let after = frames.last().expect("the rows move");
    for row in ["1", "2", "3"] {
        assert_eq!(after.items[row], before.items[row]);
    }
    assert!(queue.window.shown_error(&queue.alert).is_some());
    queue.finish();
}

#[gpui::test]
async fn a_dropped_row_moves_from_its_old_place(_cx: &mut TestAppContext) {
    let mut queue = open(1..=4).await;
    let before = queue.frame();
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(3, 1);
    queue.window.input.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    assert_eq!(top(&after, "3"), top(&before, "1"));
    follows(&frames, &before, &after);
    queue.status(all_covered([3, 1, 2, 4]), false);
    finish(queue, "reorder_entry");
}

#[gpui::test]
async fn a_refused_move_takes_the_row_back_on_the_spring(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(all_covered(1..=4), None, |fake| {
        fake.queue_move = Some(Err(BridgeError::Diagnostic {
            category: BridgeErrorCategory::Database,
            detail: "Test move refusal".into(),
        }));
    })
    .await;
    queue.decode_covers();
    queue.allow_motion();
    let before = queue.frame();
    let line = queue.window.app.host.line.clone();
    line.hold("reorder_entry");
    let end = queue.drag(3, 1);
    queue.window.input.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    let dropped = queue.frames().pop().expect("the rows move");
    line.release("reorder_entry");
    assert!(line.hand_on_next());
    queue.window.app.cx.run_until_parked();
    let frames = queue.frames();
    let back = frames.last().expect("the rows move back").clone();
    for row in ["1", "2", "3", "4"] {
        assert_eq!(top(&back, row), top(&before, row));
    }
    follows(&frames, &dropped, &back);
    assert!(queue.window.shown_error(&queue.alert).is_some());
    queue.finish();
}

#[gpui::test]
async fn tracks_put_in_up_next_fade_in_as_the_rows_move_apart(_cx: &mut TestAppContext) {
    let mut queue = open(1..=3).await;
    let before = queue.frame();
    queue.give(all_covered([1, 4, 5, 2, 3]), false);
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    follows(&frames, &before, &after);
    for row in ["4", "5"] {
        let opacities = fades_in_place(&frames, row, &after);
        assert!(opacities.len() > 4, "{row} fades over frames, not {opacities:?}");
        assert!(opacities[0] < 1. && opacities.is_sorted_by(|a, b| a <= b), "{opacities:?}");
        assert_eq!(opacities.last(), Some(&1.));
    }
    queue.finish();
}

#[gpui::test]
async fn a_track_that_playback_takes_moves_the_rows_up(_cx: &mut TestAppContext) {
    let mut queue = open(1..=3).await;
    let before = queue.frame();
    queue.give(all_covered([2, 3]), false);
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    assert_eq!([top(&after, "2"), top(&after, "3")], [top(&before, "1"), top(&before, "2")]);
    follows(&frames, &before, &after);
    let opacities = fades_in_place(&frames, "1", &before);
    assert!(opacities[0] < 1. && opacities.is_sorted_by(|a, b| a >= b), "{opacities:?}");
    queue.finish();
}

#[gpui::test]
async fn a_change_above_a_kept_row_moves_no_row(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=3, Some(4..=20)).await;
    // Past Up next and the context's heading, so a track of the context is on top.
    scroll(&mut queue, 5, px(53.), 6);
    let before = queue.frame();
    let shown = before.items.iter().filter(|(_, item)| item.rect.top >= 0.);
    let (kept, _) =
        shown.min_by(|(_, a), (_, b)| a.rect.top.total_cmp(&b.rect.top)).expect("rows are drawn");
    let kept = kept.clone();
    assert!(kept.parse::<u32>().expect("a row's number") >= 4, "Up next's {kept} is on top");
    queue.give(all_covered([2, 3]), true);
    let mut frames = vec![queue.frame()];
    for _ in 0..3 {
        assert!(!queue.next_frame(), "a row moves");
        frames.push(queue.frame());
    }
    holds(motion_frame_checks::held_item_stays(&frames, &kept, &before, &frames[0]));
    for frame in &frames {
        assert_eq!(frame.items, before.items);
    }
    queue.finish();
}

#[gpui::test]
async fn another_list_shows_at_once(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=1, Some(4..=8)).await;
    let before = queue.frame();
    queue.upcoming.give(all_covered(10..=14));
    let line = queue.window.app.host.line.clone();
    queue.window.app.cx.run_until_parked();
    while line.hand_on_next() {
        queue.window.app.cx.run_until_parked();
    }
    let after = queue.frame();
    assert!(!queue.next_frame(), "a row moves");
    for (old, new) in [("4", "10"), ("5", "11"), ("6", "12")] {
        assert_eq!(after.items[new], before.items[old]);
        assert!(!after.items.contains_key(old));
    }
    queue.finish();
}

#[gpui::test]
async fn reduced_motion_shows_the_end_at_once(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(all_covered(1..=3), None).await;
    queue.decode_covers();
    let (before, _) = remove(&mut queue, 2);
    let after = queue.frame();
    assert_eq!(top(&after, "3"), top(&before, "2"));
    assert!(!after.items.contains_key("2"));
    assert!(!queue.next_frame(), "a row moves");
    finish(queue, "remove_entry");
}

#[gpui::test]
async fn rows_at_rest_stand_where_the_model_has_them(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=2, Some(3..=6)).await;
    let table = queue.laid_out();
    let view = queue.window.input.visual.debug_bounds("queue-table").expect("the table shows");
    let (mut top, mut item, mut entries) = (-table.offset, 0, 0);
    for part in &table.parts {
        match part {
            BridgeQueuePart::Heading { height, .. } | BridgeQueuePart::Failure { height } => {
                top += height;
                item += 1;
            }
            BridgeQueuePart::Entries { count, row_height, .. } => {
                for _ in 0..*count {
                    let drawn = f64::from(f32::from(queue.row(item).top() - view.top()));
                    assert!((drawn - top).abs() <= 0.5, "item {item} at {drawn}, not {top}");
                    top += row_height;
                    item += 1;
                    entries += 1;
                }
            }
        }
    }
    assert_eq!(entries, 6);
    queue.finish();
}
