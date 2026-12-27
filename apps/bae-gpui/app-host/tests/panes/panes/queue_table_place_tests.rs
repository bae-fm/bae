//! Where the queue's rows are on screen while a move's write is out, and once
//! it returns.

use bae_gpui_bae_kit::BridgeQueueEntry;
use bae_gpui_bae_kit_services::ListAnchor;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, Bounds, Modifiers, MouseButton, Pixels, Point, TestAppContext};

use super::queue_table_tests::{scroll_down_rows, scroll_row, PITCH};
use super::queue_window::{answer, entries, entry, QueueWindow};

/// The ids of sixty entries of what's playing from.
fn sixty() -> Vec<String> {
    (0..60).map(|number| number.to_string()).collect()
}

/// What's playing from scrolled so that Track 40 is on top, where core answers
/// a move with `from`.
async fn on_track_40(from: Option<u64>) -> QueueWindow {
    let ids = sixty();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open_with(Vec::new(), Some(entries(&ids)), |fake| {
        fake.queue_move = Some(Ok(from));
    })
    .await;
    scroll_to_place(&mut queue, 40);
    queue
}

/// Scroll the queue's one part until its row at `place` is on top.
fn scroll_to_place(queue: &mut QueueWindow, place: usize) {
    // The heading above the first entry is as tall as the list's top is above
    // that entry, and it scrolls off too.
    let first = queue.row(1);
    let position = first.center();
    scroll_down_rows(queue, position, place);
    scroll_row(queue, position, -first.top());
    assert_eq!(queue.row(place + 1).top(), px(0.));
    assert_eq!(queue.titles()[0], format!("Track {place}"));
}

/// Drop the entry 43 above the entry 40, at the top, and hold the write. Where
/// the pointer is.
fn drop_43_on_top(queue: &mut QueueWindow) -> Point<Pixels> {
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(44, 41);
    queue.drop_counted("move_a_row_to_the_top_of_a_scrolled_queue", 1, end);
    assert_eq!(
        queue.window.calls("reorder_entry"),
        [r#"43, Between { above: "39", below: "40" }"#]
    );
    end
}

/// The order after that move, with `above` new tracks above it.
fn moved_43(above: usize) -> Vec<BridgeQueueEntry> {
    let mut order = sixty();
    order.retain(|id| id != "43");
    order.insert(40, "43".to_string());
    let new = (0..above).map(|number| format!("new {number}"));
    new.chain(order).map(|id| entry(&id)).collect()
}

#[gpui::test]
async fn a_row_dropped_at_the_top_of_a_scrolled_queue_shows_there(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(Some(43)).await;
    drop_43_on_top(&mut queue);
    // Core keeps Track 40, the first track on screen that was not dragged.
    let reports = queue.window.calls("upcoming.set_visible");
    assert!(reports.last().expect("a report").ends_with(", keeps"), "{reports:?}");
    assert_eq!(queue.asked("upcoming.set_visible").0, 40);

    queue.upcoming.give(moved_43(0));
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles()[..2], ["Track 43", "Track 40"]);
    queue.finish();
}

/// The person drags the entry just above the screen and drops it further down,
/// and the rows above the drop stay where they were.
#[gpui::test]
async fn a_row_dragged_from_just_above_the_screen_keeps_the_rows_on_screen(
    _cx: &mut TestAppContext,
) {
    let mut queue = on_track_40(Some(40)).await;
    queue.window.app.host.line.hold("reorder_entry");
    // The drag starts on Track 40, which the list then scrolls just off.
    let start = queue.drag(41, 42);
    scroll_row(&mut queue, start, -PITCH);
    let under = queue.row(46);
    let end = point(under.center().x, under.top() + px(2.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    assert_eq!((queue.titles()[0].as_str(), queue.row(42).top()), ("Track 41", px(0.)));

    queue.drop_counted("move_a_row_dragged_from_above_the_screen", 0, end);
    assert_eq!(
        queue.window.calls("reorder_entry"),
        [r#"40, Between { above: "44", below: "45" }"#]
    );
    assert_eq!(queue.row(42).top(), px(0.));
    assert_eq!(queue.titles()[..5], ["Track 41", "Track 42", "Track 43", "Track 44", "Track 40"]);

    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

/// At its top the table stays there, so that rows that come above the first one
/// show.
#[gpui::test]
async fn entries_above_a_queue_at_its_top_show(_cx: &mut TestAppContext) {
    let ids = sixty();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(Vec::new(), Some(entries(&ids[1..]))).await;

    queue.counted(
        WorkBudget::discrete("Entries come above a queue at its top")
            .allow_draws(1, "one draw for core's answer"),
        |_| {},
        |store, cx| answer(store, entries(&ids[..1]), true, false, cx),
    );
    assert_eq!(queue.laid_out().offset, 0.);
    assert_eq!(queue.titles()[..2], ["Track 0", "Track 1"]);
    queue.finish();
}

#[gpui::test]
async fn a_refused_drop_at_the_top_leaves_the_other_rows_in_place(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(None).await;
    let end = drop_43_on_top(&mut queue);
    queue.window.input.visual.simulate_mouse_move(end, None, Modifiers::none());
    queue.settle();
    let remove = queue.buttons("Remove from queue");
    assert_eq!(remove.len(), 1);

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles()[..2], ["Track 39", "Track 40"]);
    assert_eq!((queue.row(40).top(), queue.row(41).top()), (px(0.), PITCH));
    // The hover stays at the same height.
    assert_eq!(queue.buttons("Remove from queue"), remove);
    queue.finish();
}

#[gpui::test]
async fn tracks_added_above_during_a_move_leave_the_rows_in_place(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(Some(43)).await;
    drop_43_on_top(&mut queue);
    queue.upcoming.give(moved_43(200));
    queue.settle();
    let shown = queue.window.input.placed_texts("Track ");
    assert_eq!(queue.titles()[..2], ["Track 43", "Track 40"]);

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.window.input.placed_texts("Track "), shown);
    queue.finish();
}

#[gpui::test]
async fn a_scroll_during_a_move_reports_the_rows_where_core_has_them(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(Some(43)).await;
    let end = drop_43_on_top(&mut queue);
    queue.upcoming.give(moved_43(5));
    queue.settle();
    scroll_down_rows(&mut queue, end, 1);
    assert_eq!(queue.titles()[0], "Track 40");
    // Five new tracks, Track 0 to Track 39 and Track 43 are above Track 40.
    let reports = queue.window.calls("upcoming.set_visible");
    assert!(reports.last().expect("a report").ends_with(", keeps"), "{reports:?}");
    assert_eq!(queue.asked("upcoming.set_visible").0, 46);

    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_scroll_up_during_a_move_keeps_the_rows_in_place_at_its_return(_cx: &mut TestAppContext) {
    // The move left Track 39 where it was, above the two that it moved.
    scrolls_after_the_moves_answer(PITCH, 1, ["Track 39", "Track 43", "Track 40"]).await;
}

#[gpui::test]
async fn a_scroll_down_during_a_move_keeps_the_rows_in_place_at_its_return(
    _cx: &mut TestAppContext,
) {
    // The move left Track 44 where it was, under the place it took Track 43
    // from. Track 40, which the drop kept, is off screen above.
    scrolls_after_the_moves_answer(-PITCH, 4, ["Track 44", "Track 45", "Track 46"]).await;
}

#[gpui::test]
async fn a_scroll_past_a_screen_during_a_move_keeps_the_rows_in_place(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(Some(43)).await;
    let screen = queue.titles().len();
    let end = drop_43_on_top(&mut queue);
    queue.upcoming.give(moved_43(0));
    queue.settle();
    // The drop kept a screen of rows above the screen, so the three rows above
    // those are placeholders.
    for _ in 0..screen + 3 {
        scroll_row(&mut queue, end, PITCH);
    }
    let shown = queue.window.input.placed_texts("Track ");
    assert_eq!(queue.titles()[0], format!("Track {}", 40 - screen));
    // Core is told where it has Track 40, which the drop kept, off screen.
    assert_eq!(queue.asked("upcoming.set_visible").0, 41);

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    let after = queue.window.input.placed_texts("Track ");
    assert!(shown.iter().all(|row| after.contains(row)), "{shown:?} moved to {after:?}");
    queue.finish();
}

#[gpui::test]
async fn a_kept_row_at_the_screens_end_reports_a_screen_of_rows(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(Some(43)).await;
    let screen = queue.titles().len();
    let end = drop_43_on_top(&mut queue);
    queue.upcoming.give(moved_43(0));
    queue.settle();
    // Track 40 starts one row under the top.
    for _ in 0..screen - 2 {
        scroll_row(&mut queue, end, PITCH);
    }
    assert_eq!(queue.titles().last().map(String::as_str), Some("Track 40"));
    // Core sizes its window by the rows reported, from Track 40.
    let (first, last) = queue.asked("upcoming.set_visible");
    assert_eq!(first, 41);
    assert!(last - first + 1 >= screen, "{first} to {last} on a screen of {screen}");

    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_removed_kept_row_reports_its_place_with_the_tracks_added_above(
    _cx: &mut TestAppContext,
) {
    let mut queue = QueueWindow::open_with(Vec::new(), Some(entries(&["0", "1"])), |fake| {
        fake.queue_move = Some(Ok(None));
    })
    .await;
    queue.window.app.host.line.hold("reorder_entry");
    // The entry 1, to the gap above the entry 0, which the drop keeps.
    let end = queue.drag(2, 1);
    queue.drop_counted("move_the_second_of_two_rows_up", 0, end);
    let new = (0..200).map(|number| format!("new {number}"));
    let order = ["0", "1"].into_iter().map(String::from);
    queue.upcoming.give(new.chain(order).map(|id| entry(&id)).collect());
    queue.settle();
    queue.remove_from_menu(2);
    // The dragged row is left, and core has 200 new tracks above its place.
    assert_eq!(queue.titles(), ["Track 1"]);
    assert_eq!(queue.asked("upcoming.set_visible").0, 200);

    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

/// Scroll `by`, `times` over, once core's read has the move and before the write
/// returns. The rows on screen then start with `titles`, core is told where it
/// has Track 40, which the drop kept, and the return leaves the rows where they
/// are.
async fn scrolls_after_the_moves_answer(by: Pixels, times: usize, titles: [&str; 3]) {
    let mut queue = on_track_40(Some(43)).await;
    let end = drop_43_on_top(&mut queue);
    queue.upcoming.give(moved_43(0));
    queue.settle();
    for _ in 0..times {
        scroll_row(&mut queue, end, by);
    }
    assert_eq!(queue.asked("upcoming.set_visible").0, 41);
    let shown = queue.window.input.placed_texts("Track ");
    assert_eq!(queue.titles()[..3], titles);

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.window.input.placed_texts("Track "), shown);
    queue.finish();
}

/// What's playing from scrolled up from Track 40 while core's read answers no
/// window, until a placeholder is on top with a row that core has read under
/// it, where core answers a move with `from`. The placeholder's place, and
/// where the top of the first title under it is.
async fn under_a_placeholder(from: Option<u64>) -> (QueueWindow, usize, Pixels) {
    let mut queue = on_track_40(from).await;
    let at = queue.row(41).center();
    let (_, top) = first_title(&mut queue);
    queue.window.app.host.line.hold("subscribe_list_view");
    while first_title(&mut queue).1 == top {
        scroll_row(&mut queue, at, PITCH);
    }
    let (title, under) = first_title(&mut queue);
    assert_eq!(under, top + PITCH);
    let number = title.strip_prefix("Track ").expect("a track's title");
    let place = number.parse::<usize>().expect("a track's number") - 1;
    (queue, place, under)
}

fn first_title(queue: &mut QueueWindow) -> (String, Pixels) {
    queue.window.input.placed_texts("Track ").swap_remove(0)
}

/// Drop the entry four places under the placeholder on top between it and the
/// entry under it, and hold the write.
fn drop_under_the_placeholder(queue: &mut QueueWindow, place: usize) {
    queue.window.app.host.line.hold("reorder_entry");
    // The heading is the list's first item.
    let end = queue.drag(place + 5, place + 2);
    queue.drop_counted("move_a_row_under_a_placeholder", 0, end);
    assert_eq!(queue.window.calls("reorder_entry").len(), 1);
}

#[gpui::test]
async fn a_placeholder_on_top_keeps_its_place_as_a_row_is_dropped_under_it(
    _cx: &mut TestAppContext,
) {
    let (mut queue, place, _) = under_a_placeholder(None).await;
    drop_under_the_placeholder(&mut queue, place);
    assert_eq!(queue.asked("upcoming.set_visible").0, place);

    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_refused_drop_under_a_placeholder_leaves_the_rows_in_place(_cx: &mut TestAppContext) {
    let (mut queue, place, under) = under_a_placeholder(None).await;
    drop_under_the_placeholder(&mut queue, place);

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(first_title(&mut queue), (format!("Track {}", place + 1), under));
    queue.finish();
}

/// A move reports its kept row a row under the top while the dragged track is
/// on top. Tracks can come above it before the next frame reports another, and
/// core's answer with the rows can be ahead of its count.
#[gpui::test]
async fn a_kept_row_under_the_top_stays_there_as_tracks_come_above(_cx: &mut TestAppContext) {
    let mut queue = on_track_40(None).await;
    let store = queue.store.clone();
    let anchor = ListAnchor { position: 40, offset: PITCH };
    queue.window.app.host.line.hold("subscribe_list_count");
    queue.window.app.cx.update(|cx| {
        store.update(cx, |store, cx| store.hold_upcoming(40..50, Some(anchor), cx));
    });
    let new = (0..200).map(|number| format!("new {number}"));
    queue.upcoming.give(new.chain(sixty()).map(|id| entry(&id)).collect());
    queue.settle();
    queue.window.app.host.line.release("subscribe_list_count");
    queue.settle();
    assert_eq!(queue.titles()[..2], ["Track 39", "Track 40"]);
    assert_eq!(queue.row(241).top(), PITCH);
    queue.finish();
}

#[gpui::test]
async fn a_refused_up_next_drop_at_the_top_leaves_the_other_rows_in_place(
    _cx: &mut TestAppContext,
) {
    let ids = sixty();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue =
        QueueWindow::open_with(entries(&ids), None, |fake| fake.queue_move = Some(Ok(None))).await;
    scroll_to_place(&mut queue, 10);
    queue.window.app.host.line.hold("reorder_entry");
    // The entry 13, to the gap above the entry 10.
    let end = queue.drag(14, 11);
    queue.drop_counted("move_an_up_next_row_to_the_top_of_a_scrolled_queue", 0, end);

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles()[..2], ["Track 9", "Track 10"]);
    assert_eq!((queue.row(10).top(), queue.row(11).top()), (px(0.), PITCH));
    queue.finish();
}

/// The heading of what's playing from is above its first track.
#[gpui::test]
async fn a_refused_drop_above_the_first_upcoming_track_leaves_it_in_place(
    _cx: &mut TestAppContext,
) {
    refused_drop_above_the_first_upcoming_track(1., 0.).await;
}

#[gpui::test]
async fn a_refused_drop_keeps_the_first_upcoming_track_on_its_device_pixel_at_175_percent(
    _cx: &mut TestAppContext,
) {
    refused_drop_above_the_first_upcoming_track(1.75, 0.4).await;
}

#[gpui::test]
async fn a_refused_drop_keeps_the_first_upcoming_track_on_its_device_pixel_at_125_percent(
    _cx: &mut TestAppContext,
) {
    refused_drop_above_the_first_upcoming_track(1.25, 0.6).await;
}

/// Drop a row above the first upcoming track, under Up next and its own heading,
/// in a window at `scale` whose scroll is `past` of a device pixel beyond that
/// track's top, as a touchpad leaves it. Core refuses the move, and the track
/// stays on its device pixel.
async fn refused_drop_above_the_first_upcoming_track(scale: f32, past: f32) {
    let ids = sixty();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open_with(entries(&["u0"]), Some(entries(&ids)), |fake| {
        fake.queue_move = Some(Ok(None));
    })
    .await;
    queue.window.input.scale(scale);
    queue.settle();
    // A scroll goes no further than the rows that the list has measured.
    let first = queue.row(3);
    let position = first.center();
    for _ in 0..2 {
        scroll_row(&mut queue, position, -first.size.height);
    }
    let rest = queue.row(3).top();
    scroll_row(&mut queue, position, -rest - px(past / scale));
    queue.window.app.host.line.hold("reorder_entry");
    // The entry 3, to the gap above the entry 0.
    let end = queue.drag(6, 3);
    queue.drop_counted("move_a_row_above_the_first_upcoming_track", 1, end);
    let device_pixel = |row: Bounds<Pixels>| (f32::from(row.top()) * scale).round();
    let held = device_pixel(queue.row(4));

    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(device_pixel(queue.row(3)), held);
    queue.finish();
}
