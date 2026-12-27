//! The queue's rows move on the spring when they change, and fade as they leave
//! and come.

use bae_gpui_bae_kit::{
    motion_frame_checks, BridgeError, BridgeErrorCategory, BridgeFrame, BridgeQueueRow,
    BridgeSpring,
};
use bae_gpui_test_support::{holds, shares};
use bae_gpui_work_budgets::queue_removal_at_60_hz;
use gpui::{
    point, px, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
};

use super::queue_window::{all_covered, entry, renders, QueueWindow, FRAME};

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
async fn a_removal_draws_the_frames_that_change_a_pixel(_cx: &mut TestAppContext) {
    let mut queue = open(1..=3).await;
    queue.window.app.host.line.hold("remove_entry");
    queue.point_at(2);
    let at = queue.button("Remove from queue").expect("the row under the pointer has Remove");
    queue.window.input.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    queue.settle();
    let work = queue.window.app.counted(queue_removal_at_60_hz(), |app| {
        let pointer = &mut queue.window.input.visual;
        pointer.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        app.settle_frames(FRAME).unwrap();
    });
    assert_eq!(work.values().map(|window| window.draws).sum::<usize>(), 16);
    // The row above the removed one renders for the release, and the row that
    // moves renders in each draw that moves it.
    let mut rendered = renders(&work, "QueueEntryRow");
    rendered.sort_unstable();
    assert_eq!(rendered, [1, 14]);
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
        fake.queue_edit = Some(Err(BridgeError::diagnostic(
            BridgeErrorCategory::Database,
            "Test removal refusal",
        )));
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

/// The covers that the window paints across the cover of entry `row`: those it
/// paints under it, and those it paints over it.
fn covers_across(queue: &mut QueueWindow, row: i32) -> (Vec<i32>, Vec<i32>) {
    let pictures = queue.window.input.painted_pictures().into_iter();
    let shown: Vec<_> = pictures.filter(|(.., opacity)| *opacity > 0.).collect();
    let at = shown.iter().position(|(_, of, _)| *of == row).expect("the row's cover shows");
    let cover = shown[at].0;
    let across = |pictures: &[(gpui::Bounds<Pixels>, i32, f32)]| {
        let across = pictures.iter().filter(|(bounds, ..)| bounds.intersects(&cover));
        across.map(|(_, of, _)| *of).collect()
    };
    (across(&shown[..at]), across(&shown[at + 1..]))
}

#[gpui::test]
async fn a_dropped_row_that_comes_back_shows_above_the_others(_cx: &mut TestAppContext) {
    let mut queue = open(1..=4).await;
    let before = queue.frame();
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(4, 1);
    // Another change takes the dragged entry, whose row fades out.
    queue.give(all_covered(1..=3), false);
    for _ in 0..4 {
        assert!(queue.next_frame());
    }
    queue.window.input.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    let mut crossed = false;
    while queue.next_frame() {
        let (under, over) = covers_across(&mut queue, 4);
        assert!(over.is_empty(), "the dropped row shows under {over:?}");
        crossed |= !under.is_empty();
    }
    assert!(crossed, "the dropped row passes no other row");
    assert_eq!(top(&queue.frame(), "4"), top(&before, "1"));
    finish(queue, "reorder_entry");
}

#[gpui::test]
async fn a_refused_move_takes_the_row_back_on_the_spring(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(all_covered(1..=4), None, |fake| {
        fake.queue_move =
            Some(Err(BridgeError::diagnostic(BridgeErrorCategory::Database, "Test move refusal")));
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
async fn a_refused_drop_at_the_top_springs_back(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(all_covered(1..=20), None, |fake| {
        fake.queue_move =
            Some(Err(BridgeError::diagnostic(BridgeErrorCategory::Database, "Test move refusal")));
    })
    .await;
    queue.decode_covers();
    // Just past the heading, which is shorter than a track's row.
    let past_heading = queue.row(1).top() + px(5.);
    scroll(&mut queue, 1, past_heading, 1);
    assert_eq!(queue.row(1).top(), px(-5.));
    let line = queue.window.app.host.line.clone();
    line.hold("reorder_entry");
    queue.drag(4, 2);
    // Into the upper half of the first track, below the view's top.
    let first = queue.row(1);
    let end = point(first.center().x, first.top() + px(10.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.drop_counted("move_a_row_to_the_top_of_a_queue_past_its_heading", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"4, Above { entry_id: "1" }"#]);
    let dropped = queue.frame();
    assert!(dropped.offset > 0., "the drop leaves the queue scrolled");
    assert_eq!(top(&dropped, "1") - top(&dropped, "4"), ROW);
    queue.allow_motion();
    line.release("reorder_entry");
    assert!(line.hand_on_next());
    queue.window.app.cx.run_until_parked();
    let frames = queue.frames();
    let back = frames.last().expect("the rows move back").clone();
    assert_eq!(back.offset, 0.);
    assert_eq!(top(&back, "4") - top(&back, "1"), 3. * ROW);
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
async fn the_lone_upcoming_track_that_plays_moves_the_rows(_cx: &mut TestAppContext) {
    let mut queue = open_with_context([], Some(4..=4)).await;
    let before = queue.frame();
    queue.upcoming.give(all_covered([5]));
    queue.hand_on();
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    let gone = fades_in_place(&frames, "4", &before);
    assert!(gone[0] < 1. && gone.is_sorted_by(|a, b| a >= b), "{gone:?}");
    let come = fades_in_place(&frames, "5", &after);
    assert!(come[0] < 1. && come.is_sorted_by(|a, b| a <= b), "{come:?}");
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
async fn a_queue_emptied_and_filled_again_shows_at_once(_cx: &mut TestAppContext) {
    let mut queue = open(1..=3).await;
    queue.status(Vec::new(), false);
    queue.give(all_covered([4, 5]), false);
    assert!(!queue.next_frame(), "a row moves");
    assert_eq!(queue.frame().items.keys().collect::<std::collections::BTreeSet<_>>(), {
        ["4".to_string(), "5".to_string()].iter().collect()
    });
    queue.finish();
}

#[gpui::test]
async fn the_queues_first_rows_show_at_once(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::unread(Some(all_covered(3..=5)), |_| {}).await;
    queue.decode_covers();
    let line = queue.window.app.host.line.clone();
    line.hold("subscribe_list_view");
    line.hold("subscribe_list_count");
    queue.status(Vec::new(), true);
    queue.allow_motion();
    line.release("subscribe_list_view");
    line.release("subscribe_list_count");
    queue.hand_on();
    assert!(!queue.next_frame(), "a row moves");
    assert_eq!(queue.frame().items.len(), 3);
    queue.finish();
}

#[gpui::test]
async fn an_entry_that_arrives_as_its_placeholder_fades_in_goes_on_fading(
    _cx: &mut TestAppContext,
) {
    let mut queue = open_with_context(1..=1, Some(3..=4)).await;
    let line = queue.window.app.host.line.clone();
    line.hold("subscribe_list_view");
    queue.upcoming.give(all_covered(3..=6));
    queue.hand_on();
    for _ in 0..3 {
        assert!(queue.next_frame(), "the placeholders do not fade in");
    }
    line.release("subscribe_list_view");
    queue.hand_on();
    let shown = queue.frame();
    for row in ["5", "6"] {
        let opacity = shown.items[row].opacity;
        assert!(opacity > 0. && opacity < 1., "{row} shows at {opacity}");
    }
    queue.frames();
    queue.finish();
}

#[gpui::test]
async fn an_entry_that_arrives_under_its_placeholder_goes_on_from_its_picture(
    _cx: &mut TestAppContext,
) {
    let mut queue = open_with_context([], Some(3..=5)).await;
    let before = queue.frame();
    queue.upcoming.give(all_covered([4, 5]));
    queue.hand_on();
    for _ in 0..4 {
        assert!(queue.next_frame());
    }
    // The entry comes back after the others, where the list has yet to read it.
    let line = queue.window.app.host.line.clone();
    line.hold("subscribe_list_view");
    queue.upcoming.give(all_covered([4, 5, 3]));
    queue.hand_on();
    assert!(queue.next_frame(), "the placeholder does not fade in");
    let shown = queue.frame().items["3"];
    assert!(shown.opacity > 0. && shown.opacity < 1., "the row is part of the way out");
    line.release("subscribe_list_view");
    queue.hand_on();
    let back = queue.frame().items["3"];
    assert!(back.rect.distance(shown.rect) <= 0.5, "the row jumps from {shown:?} to {back:?}");
    assert!((back.opacity - shown.opacity).abs() <= 0.02, "{back:?} goes on from {shown:?}");
    let came = queue.frame();
    let frames = queue.frames();
    let opacities: Vec<_> = frames.iter().map(|frame| frame.items["3"].opacity).collect();
    assert!(opacities.is_sorted_by(|a, b| a <= b), "{opacities:?}");
    assert_eq!(opacities.last(), Some(&1.));
    let after = frames.last().expect("the row moves").clone();
    assert_eq!(top(&after, "3"), top(&before, "5"));
    // The other rows are still on their way from the change before.
    let back_alone = |mut frame: BridgeFrame| {
        frame.items.retain(|row, _| row == "3");
        frame
    };
    let path: Vec<_> = frames.into_iter().map(back_alone).collect();
    follows(&path, &back_alone(came), &back_alone(after));
    queue.finish();
}

#[gpui::test]
async fn a_shuffle_moves_the_rows_on_the_spring(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=1, Some(3..=5)).await;
    let before = queue.frame();
    queue.give_shuffled_status();
    queue.hand_on();
    let frames = queue.frames();
    let after = frames.last().expect("the rows move").clone();
    assert_eq!([top(&after, "5"), top(&after, "3")], [top(&before, "3"), top(&before, "5")]);
    follows(&frames, &before, &after);
    queue.finish();
}

#[gpui::test]
async fn another_list_shows_at_once(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=1, Some(4..=8)).await;
    let before = queue.frame();
    queue.upcoming.give_another_play(all_covered(10..=14));
    queue.hand_on();
    let after = queue.frame();
    assert!(!queue.next_frame(), "a row moves");
    for (old, new) in [("4", "10"), ("5", "11"), ("6", "12")] {
        assert_eq!(after.items[new], before.items[old]);
        assert!(!after.items.contains_key(old));
    }
    queue.finish();
}

#[gpui::test]
async fn a_shorter_list_shows_at_once_with_the_queue_scrolled_past_its_end(
    _cx: &mut TestAppContext,
) {
    // More rows than `covered` has covers for.
    let numbered = |numbers: std::ops::RangeInclusive<u32>| {
        numbers.map(|number| entry(&number.to_string())).collect::<Vec<_>>()
    };
    let mut queue = QueueWindow::open(Vec::new(), Some(numbered(4..=60))).await;
    queue.allow_motion();
    scroll(&mut queue, 3, px(53.), 40);
    queue.upcoming.give_another_play(numbered(70..=72));
    queue.hand_on();
    assert!(!queue.next_frame(), "a row moves");
    assert_eq!(queue.titles(), ["Track 70", "Track 71", "Track 72"]);
    queue.finish();
}

#[gpui::test]
async fn a_row_that_leaves_with_no_look_kept_is_reported(_cx: &mut TestAppContext) {
    let mut queue = open(1..=3).await;
    let reporter = queue.record_bugs();
    queue.forget_looks();
    queue.give_up_next(all_covered([1, 3]));
    queue.frames();
    let details: Vec<_> = reporter.reports().into_iter().map(|(_, detail)| detail).collect();
    assert_eq!(details, ["A queue row that leaves the screen has no look kept"]);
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

/// Check that the list draws each of the six entries' rows where the model has
/// it.
#[track_caller]
fn rows_stand_where_the_model_has_them(queue: &mut QueueWindow) {
    let table = queue.laid_out();
    let view = queue.window.input.visual.debug_bounds("queue-table").expect("the table shows");
    let mut entries = 0;
    for (item, placed) in table.rows().into_iter().enumerate() {
        if !matches!(placed.row, BridgeQueueRow::Entry { .. }) {
            continue;
        }
        let drawn = f64::from(f32::from(queue.row(item).top() - view.top()));
        let top = placed.top - table.drawn_offset();
        assert!((drawn - top).abs() <= 0.5, "item {item} at {drawn}, not {top}");
        entries += 1;
    }
    assert_eq!(entries, 6);
}

#[gpui::test]
async fn rows_at_rest_stand_where_the_model_has_them(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=2, Some(3..=6)).await;
    rows_stand_where_the_model_has_them(&mut queue);
    queue.finish();
}

/// At 175%, GPUI draws a row's 53 points as 93 device pixels.
#[gpui::test]
async fn rows_at_175_percent_stand_where_the_model_has_them(_cx: &mut TestAppContext) {
    let mut queue = open_with_context(1..=2, Some(3..=6)).await;
    queue.window.input.scale(1.75);
    queue.settle();
    rows_stand_where_the_model_has_them(&mut queue);
    queue.finish();
}

/// At 125%, the model's sums put a row that starts at the list's foot a float's
/// rounding above it, and the list draws none of the row.
#[gpui::test]
async fn a_row_that_starts_at_the_lists_foot_leaves_with_no_bug(_cx: &mut TestAppContext) {
    let mut queue = open(1..=8).await;
    queue.window.input.scale(1.25);
    queue.settle();
    let table = queue.laid_out();
    let taller = table.rows()[5].top - table.view_height;
    let mut window = queue.window.input.visual.update(|window, _| window.viewport_size());
    window.height += px(taller as f32);
    queue.window.input.resize(window);
    queue.settle();
    let table = queue.laid_out();
    let shows = table.view_height - table.rows()[5].top;
    assert!(shows > 0. && shows < 0.001, "{shows} of the row at the foot shows");
    queue.give_up_next(all_covered([9, 1, 2, 3, 4, 5, 6, 7, 8]));
    queue.frames();
    queue.finish();
}
