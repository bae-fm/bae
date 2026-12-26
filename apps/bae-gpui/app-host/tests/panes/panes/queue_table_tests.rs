//! The queue's table: the Mac's `QueueTableTests`.

use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgePlaybackContext, BridgePlaybackSourceKind,
    BridgeQueueStatus, BridgeRepeatMode, BridgeTrackRating,
};
use bae_gpui_fake_core::FakeUpcomingAnswer;
use bae_gpui_work_budgets::{answered_input, WorkBudget};
use gpui::{
    point, px, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
};

use super::queue_window::{answer, entries, entry, renders, QueueWindow};
use crate::now_playing_window::queue_status_of;

/// A queue row's height, with the gap under it.
const PITCH: Pixels = px(53.);

/// The queue with three entries in Up next, at table items 1 to 3.
async fn three() -> QueueWindow {
    QueueWindow::open(entries(&["a", "b", "c"]), None).await
}

#[gpui::test]
async fn drop_reorders(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c", "d"]), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    // The gap before the third entry.
    let end = queue.drag(1, 3);
    queue.release(end);
    // The table shows the move before core's write returns.
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track c", "Track d"]);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"a, Between { above: "b", below: "c" }"#]);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn remove_leaves_at_once(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    queue.window.app.host.line.hold("remove_entry");
    queue.remove_from_menu(3);
    assert_eq!(queue.window.calls("remove_entry"), ["c"]);
    assert_eq!(queue.titles(), ["Track a", "Track b"]);
    // The write returns while core's lane still has the entry, so the row is back.
    queue.window.app.host.line.release("remove_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track a", "Track b", "Track c"]);
    queue.finish();
}

#[gpui::test]
async fn holds_only_near_the_viewport(_cx: &mut TestAppContext) {
    let upcoming = (0..5_000).map(|index| entry(&index.to_string())).collect();
    let mut queue = QueueWindow::open(Vec::new(), Some(upcoming)).await;
    let reads: Vec<u64> = ["subscribe_list_view", "upcoming.set_visible"]
        .iter()
        .flat_map(|name| queue.window.calls(name))
        .map(|arguments| {
            let last = arguments.rsplit(", ").next().expect("a window's last row");
            last.parse().expect("a row number")
        })
        .collect();
    assert!(!reads.is_empty());
    assert!(reads.iter().all(|last| *last < 600), "{reads:?}");
    // A scroll lets go of the rows that leave the view and asks for those that
    // come. An entry's title has its place in the list.
    let before = queue.asked("upcoming.set_visible");
    let at = queue.row(1).center();
    // Each turn goes a row down, and the view's top cuts the first row asked for,
    // so these turns take that row past the last one asked for at the top.
    scroll_down(&mut queue, at, before.1 + 2);
    let shown: Vec<usize> = queue
        .titles()
        .iter()
        .map(|title| title["Track ".len()..].parse().expect("a place"))
        .collect();
    let scrolled = queue.asked("upcoming.set_visible");
    assert!(scrolled.0 > before.1, "{before:?} {scrolled:?}");
    // The view's top cuts the first row asked for, whose title is above the view.
    assert_eq!(Some(&(scrolled.0 + 1)), shown.first());
    assert_eq!(Some(&scrolled.1), shown.last());
    // The shuffled list that replaces this one is asked for at the same places.
    let store = queue.store.clone();
    queue
        .window
        .app
        .cx
        .update(|cx| store.update(cx, |store, cx| answer(store, Vec::new(), true, true, cx)));
    queue.settle();
    assert_eq!(queue.asked("subscribe_list_view"), scrolled);
    queue.finish();
}

#[gpui::test]
async fn the_queue_keeps_its_lists_top_row_only_while_it_is_on_top(_cx: &mut TestAppContext) {
    let upcoming = (0..60).map(|index| entry(&index.to_string())).collect();
    let up_next = entries(&["u0", "u1", "u2", "u3", "u4"]);
    let mut queue = QueueWindow::open(up_next, Some(upcoming)).await;
    let keeps = |queue: &QueueWindow| {
        let reports = queue.window.calls("upcoming.set_visible");
        reports.last().is_some_and(|report| report.ends_with(", keeps"))
    };
    assert!(!keeps(&queue));
    let at = queue.row(1).center();
    // A track of what's playing from on top.
    scroll_down_rows(&mut queue, at, 12);
    assert!(keeps(&queue));
    // An Up next entry on top.
    scroll_up(&mut queue, at, 10);
    assert!(!keeps(&queue));
    // The heading of what's playing from on top.
    scroll_down_rows(&mut queue, at, 4);
    assert!(!keeps(&queue));
    scroll_down_rows(&mut queue, at, 6);
    assert!(keeps(&queue));
    scroll_up(&mut queue, at, 20);
    assert!(!keeps(&queue));
    queue.finish();
}

#[gpui::test]
async fn removes_several_rows(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c", "d", "e"]), None).await;
    queue.status(entries(&["a", "c", "e"]), false);
    assert_eq!(queue.titles(), ["Track a", "Track c", "Track e"]);
    queue.finish();
}

#[gpui::test]
async fn no_drag_during_removal(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    queue.window.app.host.line.hold("remove_entry");
    queue.remove_from_menu(1);
    assert_eq!(queue.titles(), ["Track b", "Track c"]);
    // The removed entry's item draws nothing, so the rows are items 2 and 3. The press
    // picks a row, and the drag it refuses then builds no row again.
    let at = queue.row(2).center();
    queue.window.input.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.window.app.take_work();
    let carried = at + point(px(0.), px(8.));
    queue.window.input.visual.simulate_mouse_move(carried, MouseButton::Left, Modifiers::none());
    queue.settle();
    let work = queue.window.app.take_work();
    assert_eq!(renders(&work, "QueueEntryRow"), Vec::<usize>::new());
    queue.release(carried);
    let end = queue.drag(2, 3);
    assert!(!queue.window.app.cx.update(|cx| cx.has_active_drag()));
    queue.release(end);
    assert!(queue.window.calls("reorder_entry").is_empty());
    assert_eq!(queue.titles(), ["Track b", "Track c"]);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}

#[gpui::test]
async fn a_track_queued_twice_moves_by_its_own_entry(_cx: &mut TestAppContext) {
    let mut again = entry("a");
    again.entry_id = "a again".into();
    let mut up_next = entries(&["a", "b"]);
    up_next.push(again);
    let mut queue = QueueWindow::open(up_next, None).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(3, 1);
    queue.release(end);
    assert_eq!(queue.titles(), ["Track a", "Track a", "Track b"]);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"a again, Above { entry_id: "a" }"#]);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_refused_move_puts_the_row_back(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(entries(&["a", "b", "c"]), None, |fake| {
        fake.queue_move = Some(Err(BridgeError::Diagnostic {
            category: BridgeErrorCategory::Database,
            detail: "Test move refusal".into(),
        }));
    })
    .await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    queue.release(end);
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track c"]);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track a", "Track b", "Track c"]);
    assert!(queue.window.shown_error(&queue.alert).is_some());
    queue.finish();
}

#[gpui::test]
async fn a_shuffle_keeps_the_old_rows_until_the_new_ones_arrive(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), Some(entries(&["a", "b", "c"]))).await;
    let store = queue.store.clone();
    queue
        .window
        .app
        .cx
        .update(|cx| store.update(cx, |store, cx| answer(store, Vec::new(), true, true, cx)));
    queue.window.app.cx.run_until_parked();
    assert!(queue.window.app.host.line.hand_on("subscribe_list_count"));
    queue.window.app.cx.run_until_parked();
    // The new order's count has arrived, and its rows have not.
    assert_eq!(queue.titles(), ["Track a", "Track b", "Track c"]);
    queue.settle();
    assert_eq!(queue.titles(), ["Track c", "Track b", "Track a"]);
    queue.finish();
}

#[gpui::test]
async fn tracks_from_elsewhere_go_into_up_next_at_the_gap(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    // The gap before the second entry.
    let row = queue.row(2);
    let end = point(row.center().x, row.top() + px(2.));
    queue.drag_tracks(end);
    queue.counted(
        answered_input("drop_tracks_into_up_next", 1),
        |window| window.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none()),
        |store, cx| answer(store, entries(&["a", "x", "y", "b", "c"]), false, false, cx),
    );
    assert_eq!(queue.window.calls("insert_in_queue"), [r#"["x", "y"], 1"#]);
    let shown = ["Track a", "Track x", "Track y", "Track b", "Track c"];
    assert_eq!(queue.titles(), shown);
    queue.finish();
}

#[gpui::test]
async fn a_playing_from_row_dropped_on_up_next_adds_its_track(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b"]), Some(entries(&["c", "d"]))).await;
    // Item 4 is the first of Playing from; the gap before the second of Up next.
    let end = queue.drag(4, 2);
    // Core's added entry has an id of its own, apart from the entry it came from.
    let mut added = entries(&["a", "c", "b"]);
    added[1].entry_id = "c added".into();
    queue.counted(
        answered_input("drop_playing_from_entry_into_up_next", 1),
        |window| window.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none()),
        |store, cx| answer(store, added, true, false, cx),
    );
    assert_eq!(queue.window.calls("insert_in_queue"), [r#"["c"], 1"#]);
    assert!(queue.window.calls("reorder_entry").is_empty());
    assert_eq!(queue.titles(), ["Track a", "Track c", "Track b", "Track c", "Track d"]);
    queue.finish();
}

/// The queue whose read of what's playing from failed.
async fn failed_read() -> QueueWindow {
    QueueWindow::open_with(Vec::new(), Some(Vec::new()), |fake| {
        fake.upcoming = Some(FakeUpcomingAnswer::Fails(BridgeError::Diagnostic {
            category: BridgeErrorCategory::DatabaseBusy,
            detail: "Test read failure".into(),
        }));
    })
    .await
}

#[gpui::test]
async fn retry_reads_what_is_playing_from_again(_cx: &mut TestAppContext) {
    let mut queue = failed_read().await;
    assert!(queue.words().contains(&"Could not read the rest of the queue".into()));
    let reads = queue.window.calls("upcoming_queries").len();
    let at = queue.button("Retry").expect("the failure offers Retry");
    queue.upcoming.give(entries(&["x", "y"]));
    queue.counted(
        // The count and the rows each answer, and the row that appears under the
        // pointer takes the hover.
        answered_input("retry_upcoming", 3),
        |window| window.visual.simulate_click(at, Modifiers::none()),
        |_, _| {},
    );
    assert_eq!(queue.window.calls("upcoming_queries").len(), reads + 1);
    assert_eq!(queue.titles(), ["Track x", "Track y"]);
    assert!(!queue.words().contains(&"Could not read the rest of the queue".into()));
    queue.finish();
}

#[gpui::test]
async fn details_opens_why_the_read_failed(_cx: &mut TestAppContext) {
    let mut queue = failed_read().await;
    let at = queue.button("Details").expect("the failure offers Details");
    queue.counted(
        answered_input("queue_failure_details", 0),
        |window| window.visual.simulate_click(at, Modifiers::none()),
        |_, _| {},
    );
    let words = queue.words();
    let shown =
        words.iter().any(|words| words.replace('\u{a0}', " ").contains("Test read failure"));
    assert!(shown, "{words:?}");
    queue.press("OK");
    queue.finish();
}

#[gpui::test]
async fn tracks_from_elsewhere_go_into_an_empty_queue(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    let end = point(px(100.), px(100.));
    queue.drag_tracks(end);
    queue.counted(
        answered_input("drop_tracks_into_empty_queue", 1),
        |window| window.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none()),
        |store, cx| answer(store, entries(&["x", "y"]), false, false, cx),
    );
    assert_eq!(queue.window.calls("insert_in_queue"), [r#"["x", "y"], 0"#]);
    assert_eq!(queue.titles(), ["Track x", "Track y"]);
    assert!(!queue.words().contains(&"No tracks in the queue".into()));
    queue.finish();
}

#[gpui::test]
async fn tracks_dropped_below_a_removed_row_go_where_the_line_shows(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    queue.window.app.host.line.hold("remove_entry");
    queue.remove_from_menu(1);
    // The gap above c, under the removed row's item.
    let row = queue.row(3);
    let end = point(row.center().x, row.top() + px(2.));
    queue.drag_tracks(end);
    queue.counted(
        // Core's answer has the tracks and no removed entry, so the rows under
        // the pointer move and take the hover once more.
        answered_input("drop_tracks_below_a_removed_row", 2),
        |window| window.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none()),
        |store, cx| answer(store, entries(&["b", "x", "y", "c"]), false, false, cx),
    );
    assert_eq!(queue.window.calls("insert_in_queue"), [r#"["x", "y"], 1"#]);
    queue.window.app.host.line.release("remove_entry");
    queue.finish();
}

/// Whether a screen reader reads the row of the track titled `title` as picked.
fn picked(queue: &mut QueueWindow, title: &str) -> bool {
    let tree = queue.window.input.tree();
    let row = tree["nodes"]
        .as_object()
        .expect("GPUI reports nodes")
        .values()
        .find(|node| node["aria"]["role"] == "ListItem" && node["aria"]["label"] == title)
        .expect("the row is in the tree");
    row["aria"]["selected"] == true
}

#[gpui::test]
async fn a_pick_renders_only_the_picked_row(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    queue.window.input.activate_accessibility();
    queue.settle();
    let at = queue.row(1).center();
    queue.counted(
        WorkBudget::discrete("Pick a queue row")
            .allow_draws(3, "GPUI draws the press, the release and the picked row"),
        |window| window.visual.simulate_click(at, Modifiers::control()),
        |_, _| {},
    );
    assert!(picked(&mut queue, "Track a"));
    // Picked through the store, since a press renders each view of the window.
    let ui = queue.ui.clone();
    let work = queue.window.app.counted(
        WorkBudget::discrete("Pick a second queue row").allow_draws(1, "one draw for the pick"),
        |app| app.cx.update(|cx| ui.update(cx, |ui, cx| ui.set_track_picked("b".into(), true, cx))),
    );
    assert_eq!(renders(&work, "QueueEntryRow"), [1]);
    assert!(picked(&mut queue, "Track b"));
    queue.finish();
}

#[gpui::test]
async fn a_heart_renders_only_its_row(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    let mut hearted = entries(&["a", "b", "c"]);
    hearted[1].track.rating = BridgeTrackRating::Heart { hearted: true };
    let work = queue.counted(
        WorkBudget::discrete("A heart arrives on a queued track")
            .allow_draws(1, "one draw for core's answer"),
        |_| {},
        |store, cx| answer(store, hearted, false, false, cx),
    );
    assert_eq!(renders(&work, "QueueEntryRow"), [1]);
    let row = queue.row(2);
    assert!(row.contains(&queue.painted("Hearted").center()));
    queue.finish();
}

#[gpui::test]
async fn a_hover_renders_the_row_left_and_the_row_entered(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    queue.point_at(1);
    let at = queue.row(2).center();
    let work = queue.counted(
        answered_input("move_to_another_queue_row", 0),
        |window| window.visual.simulate_mouse_move(at, None, Modifiers::none()),
        |_, _| {},
    );
    assert_eq!(renders(&work, "QueueEntryRow"), [1, 1]);
    // Remove shows on the row under the pointer, and on no other.
    let remove = queue.buttons("Remove from queue");
    assert_eq!(remove.len(), 1);
    assert!(queue.row(2).contains(&remove[0]));
    queue.finish();
}

/// Turn the wheel at `position` `rows` times. Each turn goes a row down the
/// list, which lays out one row past its end.
fn scroll_down(queue: &mut QueueWindow, position: Point<Pixels>, rows: usize) {
    for _ in 0..rows {
        queue.window.input.wheel(position, point(0., -5.));
        queue.settle();
    }
}

#[gpui::test]
async fn queue_rows_ahead_of_their_count_move_no_row_at_the_end(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(Vec::new(), Some(entries(&ids))).await;
    let at = queue.row(1).center();
    scroll_down(&mut queue, at, 60);
    let before = queue.window.input.placed_texts("Track ");
    assert_eq!(before.last().map(|(title, _)| title.as_str()), Some("Track 59"), "{before:?}");

    let line = queue.window.app.host.line.clone();
    line.hold("subscribe_list_count");
    let mut grown = entries(&["new"]);
    grown.extend(entries(&ids));
    queue.upcoming.give(grown);
    queue.window.app.cx.run_until_parked();
    assert!(line.hand_on("subscribe_list_view"), "the rows owe no answer");
    queue.window.app.cx.run_until_parked();
    assert_eq!(queue.window.input.placed_texts("Track "), before);
    line.release("subscribe_list_count");
    queue.settle();

    assert_eq!(queue.window.input.placed_texts("Track "), before);
    queue.finish();
}

/// A long drag scrolls the dragged row's old place out of the rows that the
/// lane's list reads, so the held move has no entry for it.
#[gpui::test]
async fn a_held_move_of_an_unread_row(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..200).map(|number| format!("c{number}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(Vec::new(), Some(entries(&ids))).await;
    queue.window.app.host.line.hold("reorder_entry");
    // Where the dragged entry's row is while the list is at its top.
    let old_place = queue.row(1);
    let at = queue.drag(1, 2);
    scroll_down(&mut queue, at, 30);
    assert!(queue.asked("upcoming.set_visible").0 > 0, "the old place is read still");

    queue.drop_counted("move_a_row_from_an_unread_place", 0, at);
    let calls = queue.window.calls("reorder_entry");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].starts_with("c0, Between"), "{calls:?}");
    assert!(queue.titles().iter().any(|title| title == "Track c0"));

    // The old place is a placeholder until the write returns.
    scroll_up(&mut queue, at, 40);
    assert!(queue.shows_placeholder_in(old_place), "{:?}", queue.words());
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_drop_beside_its_own_place_sends_nothing(_cx: &mut TestAppContext) {
    let mut queue = three().await;
    // The gap under the second entry, above the third.
    let end = queue.drag(2, 3);
    queue.drop_counted("drop_a_row_where_it_is", 0, end);
    assert!(queue.window.calls("reorder_entry").is_empty());
    assert_eq!(queue.titles(), ["Track a", "Track b", "Track c"]);
    queue.finish();
}

fn scroll_up(queue: &mut QueueWindow, position: Point<Pixels>, rows: usize) {
    for _ in 0..rows {
        scroll_row(queue, position, PITCH);
    }
}

/// Scrolls the queue down a row's height at a time, so each row it passes is
/// read before the next step.
fn scroll_down_rows(queue: &mut QueueWindow, position: Point<Pixels>, rows: usize) {
    for _ in 0..rows {
        scroll_row(queue, position, -PITCH);
    }
}

fn scroll_row(queue: &mut QueueWindow, position: Point<Pixels>, by: Pixels) {
    queue.window.input.visual.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), by)),
        ..Default::default()
    });
    queue.settle();
}

#[gpui::test]
async fn a_row_dropped_at_the_top_of_a_scrolled_queue_shows_there(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open_with(Vec::new(), Some(entries(&ids)), |fake| {
        fake.queue_move = Some(Ok(Some(43)));
    })
    .await;
    // The heading above the first entry is as tall as the list's top is above
    // that entry, and it scrolls off too.
    let first = queue.row(1);
    let position = first.center();
    scroll_down_rows(&mut queue, position, 40);
    scroll_row(&mut queue, position, -first.top());
    assert_eq!((queue.row(41).top(), queue.titles()[0].as_str()), (px(0.), "Track 40"));
    queue.window.app.host.line.hold("reorder_entry");
    // The entry 43, to the gap above the entry 40.
    let end = queue.drag(44, 41);
    queue.drop_counted("move_a_row_to_the_top_of_a_scrolled_queue", 1, end);
    assert_eq!(
        queue.window.calls("reorder_entry"),
        [r#"43, Between { above: "39", below: "40" }"#]
    );
    let reports = queue.window.calls("upcoming.set_visible");
    assert!(!reports.last().expect("a report").ends_with(", keeps"), "{reports:?}");

    let mut order = ids.clone();
    order.retain(|id| *id != "43");
    order.insert(40, "43");
    queue.upcoming.give(entries(&order));
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles()[..2], ["Track 43", "Track 40"]);
    queue.finish();
}

#[gpui::test]
async fn a_drop_names_its_gap_after_playback_takes_a_row(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    // Core's answer is the entry's place once playback took five.
    let mut queue =
        QueueWindow::open_with(entries(&ids), None, |fake| fake.queue_move = Some(Ok(Some(5))))
            .await;
    queue.window.app.host.line.hold("reorder_entry");
    let position = queue.row(1).center();
    scroll_down(&mut queue, position, 5);
    // The entry 10, which scrolls off screen under the drag.
    let at = queue.drag(11, 11);
    scroll_down(&mut queue, at, 35);
    queue.status(entries(&ids[5..]), false);
    // Entry 10 is now Up next's sixth, still above the screen.
    scroll_up(&mut queue, at, 32);
    // The gap between 14 and 15.
    let row = queue.row(11);
    let end = point(row.center().x, row.top() + px(2.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.drop_counted("move_a_row_that_playback_shifted_off_screen", 0, end);
    assert_eq!(
        queue.window.calls("reorder_entry"),
        [r#"10, Between { above: "14", below: "15" }"#]
    );
    let moved = queue.titles();
    // Core's rows arrive in the new order before its write returns.
    let mut order = ids[5..].to_vec();
    order.retain(|id| *id != "10");
    order.insert(9, "10");
    queue.status(entries(&order), false);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), moved);
    queue.finish();
}

#[gpui::test]
async fn a_move_that_returns_after_a_scroll_past_the_drop_keeps_the_rows_and_the_hover(
    _cx: &mut TestAppContext,
) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(entries(&ids), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    queue.drop_counted("move_a_row_and_scroll_past_it", 0, end);
    let mut order = ids.clone();
    order.swap(0, 1);
    queue.status(entries(&order), false);
    scroll_down(&mut queue, end, 6);
    queue.window.input.visual.simulate_mouse_move(end, None, Modifiers::none());
    queue.settle();
    let titles = queue.titles();
    let remove = queue.buttons("Remove from queue");
    assert_eq!(remove.len(), 1);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), titles);
    assert_eq!(queue.buttons("Remove from queue"), remove);
    queue.finish();
}

/// Up next a, b, c, d with a moved above c and the write held, so that the rows
/// show b, a, c, d.
async fn moving() -> QueueWindow {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c", "d"]), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    queue.drop_counted("move_a_row_and_hold_the_write", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"a, Between { above: "b", below: "c" }"#]);
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track c", "Track d"]);
    queue
}

#[gpui::test]
async fn rows_that_change_during_a_move_show_when_it_returns(_cx: &mut TestAppContext) {
    let mut queue = moving().await;
    queue.status(entries(&["a", "c", "d"]), false);
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track c", "Track d"]);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track a", "Track c", "Track d"]);
    queue.finish();
}

#[gpui::test]
async fn up_next_takes_no_dropped_tracks_during_its_move(_cx: &mut TestAppContext) {
    let mut queue = moving().await;
    // Playback takes b, so the rows are no longer the stored ones.
    queue.status(entries(&["a", "c", "d"]), false);
    // The gap above c, which is table item 4, under a's old place.
    let row = queue.row(4);
    let end = point(row.center().x, row.top() + px(2.));
    queue.drag_tracks(end);
    queue.drop_counted("drop_tracks_on_up_next_during_its_move", 0, end);
    assert!(queue.window.calls("insert_in_queue").is_empty());
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track c", "Track d"]);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn up_next_takes_no_context_row_during_its_move(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), Some(entries(&["d"]))).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    queue.drop_counted("move_a_row_above_what_is_playing_from", 0, end);
    // d's row, under the two headings, a's old place and Up next's three rows,
    // dragged above c.
    let end = queue.drag(6, 4);
    queue.drop_counted("drop_a_context_row_on_up_next_during_its_move", 0, end);
    assert!(queue.window.calls("insert_in_queue").is_empty());
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track c", "Track d"]);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_row_removed_during_a_move_stays_away(_cx: &mut TestAppContext) {
    let mut queue = moving().await;
    queue.window.app.host.line.hold("remove_entry");
    // c's row, under the heading, a's old place, b and a.
    queue.remove_from_menu(4);
    assert_eq!(queue.window.calls("remove_entry"), ["c"]);
    queue.status(entries(&["b", "a", "d"]), false);
    queue.window.app.host.line.release("remove_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track d"]);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track b", "Track a", "Track d"]);
    queue.finish();
}

#[gpui::test]
async fn a_lane_emptied_during_a_move_shows_no_rows(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), Some(entries(&["d"]))).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    queue.drop_counted("move_a_row_of_a_lane_that_then_empties", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"a, Between { above: "b", below: "c" }"#]);
    queue.status(Vec::new(), true);
    assert_eq!(queue.titles(), ["Track d"]);
    assert!(!queue.words().contains(&"Up next".into()));
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn rows_past_the_kept_ones_wait_for_the_move(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(entries(&ids), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    queue.drop_counted("move_a_row_of_a_long_lane", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"0, Between { above: "1", below: "2" }"#]);
    scroll_down(&mut queue, end, 40);
    // Rows past the ones that the held move kept.
    assert!(queue.titles().is_empty(), "{:?}", queue.titles());
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert!(queue.titles().contains(&"Track 45".to_string()), "{:?}", queue.titles());
    queue.finish();
}

/// Whether the row of the list's item `index` starts at the gap nearest `at`,
/// where the drop line showed.
fn starts_at(queue: &mut QueueWindow, index: usize, at: Point<Pixels>) -> bool {
    (queue.row(index).top() - at.y).abs() <= PITCH / 2.
}

#[gpui::test]
async fn a_drop_shows_its_move_after_playback_passes_the_row_off_screen(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    // Core's answer is the entry's place once playback took the first one.
    let mut queue =
        QueueWindow::open_with(entries(&ids), None, |fake| fake.queue_move = Some(Ok(Some(1))))
            .await;
    queue.window.app.host.line.hold("reorder_entry");
    // The third entry, which scrolls off screen under the drag.
    let end = queue.drag(3, 4);
    scroll_down(&mut queue, end, 40);
    queue.status(entries(&ids[1..]), false);
    queue.drop_counted("move_a_row_that_playback_passed_off_screen", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"2, Between { above: "43", below: "44" }"#]);
    assert!(starts_at(&mut queue, 44, end), "{:?}", queue.titles());
    let moved = queue.titles();
    let numbers = [41, 42, 43, 2, 44, 45, 46, 47, 48, 49, 50];
    assert_eq!(moved, numbers.map(|number| format!("Track {number}")));
    // Core's rows arrive in the new order before its write returns.
    let mut order = ids[1..].to_vec();
    order.retain(|id| *id != "2");
    order.insert(42, "2");
    queue.status(entries(&order), false);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), moved);
    queue.finish();
}

#[gpui::test]
async fn a_refused_move_of_a_row_above_the_screen_keeps_the_rows_on_screen(
    _cx: &mut TestAppContext,
) {
    let ids: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue =
        QueueWindow::open_with(entries(&ids), None, |fake| fake.queue_move = Some(Ok(None))).await;
    queue.window.app.host.line.hold("reorder_entry");
    // The third entry, which scrolls off screen under the drag.
    let end = queue.drag(3, 4);
    scroll_down(&mut queue, end, 40);
    queue.drop_counted("move_a_row_above_the_screen_that_core_refuses", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"2, Between { above: "42", below: "43" }"#]);
    let numbers = [40, 41, 42, 2, 43, 44, 45, 46, 47, 48, 49];
    assert_eq!(queue.titles(), numbers.map(|number| format!("Track {number}")));
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    let numbers = [40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50];
    assert_eq!(queue.titles(), numbers.map(|number| format!("Track {number}")));
    queue.finish();
}

#[gpui::test]
async fn a_dropped_entry_that_left_its_lane(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open_with(entries(&["a", "b", "c", "d"]), None, |fake| {
        fake.queue_move = Some(Ok(None));
    })
    .await;
    queue.window.app.host.line.hold("reorder_entry");
    queue.drag(1, 3);
    queue.status(entries(&["b", "c", "d"]), false);
    // Below c, above d.
    let row = queue.row(3);
    let end = point(row.center().x, row.top() + px(2.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.drop_counted("drop_an_entry_that_playback_took", 0, end);
    // Core moves nothing for an entry that left Up next.
    assert_eq!(queue.window.calls("reorder_entry"), [r#"a, Between { above: "c", below: "d" }"#]);
    assert_eq!(queue.titles(), ["Track b", "Track c", "Track a", "Track d"]);
    assert!(starts_at(&mut queue, 3, end));
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track b", "Track c", "Track d"]);
    queue.finish();
}

#[gpui::test]
async fn a_drop_past_the_end_of_a_shrunk_lane_shows_the_dragged_row(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c"]), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    queue.drag(3, 2);
    queue.status(entries(&["a"]), false);
    // Below a, the only row left.
    let row = queue.row(1);
    let end = point(row.center().x, row.bottom() - px(2.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.drop_counted("drop_an_entry_below_a_lane_that_shrank", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"c, Below { entry_id: "a" }"#]);
    assert_eq!(queue.titles(), ["Track a", "Track c"]);
    assert!(starts_at(&mut queue, 2, end));
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track a"]);
    queue.finish();
}

#[gpui::test]
async fn a_drop_after_playback_advances_moves_the_dragged_entry(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c", "d"]), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    queue.drag(3, 2);
    queue.status(entries(&["b", "c", "d"]), false);
    // Above b, the first row.
    let row = queue.row(1);
    let end = point(row.center().x, row.top() + px(2.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.drop_counted("move_a_row_after_playback_advances", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"c, Above { entry_id: "b" }"#]);
    assert_eq!(queue.titles(), ["Track c", "Track b", "Track d"]);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_drop_one_row_away_after_playback_advances_is_no_stay(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b", "c", "d"]), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    // The third entry, c.
    queue.drag(3, 2);
    queue.status(entries(&["b", "c", "d"]), false);
    // Below d, the row after c: two rows away before playback took a.
    let row = queue.row(3);
    let end = point(row.center().x, row.bottom() - px(2.));
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    queue.drop_counted("move_a_row_one_away_after_playback_advances", 0, end);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"c, Below { entry_id: "d" }"#]);
    let moved = ["Track b", "Track d", "Track c"];
    assert_eq!(queue.titles(), moved);
    let work = queue.counted(
        WorkBudget::discrete("Core's rows arrive in the order the drop left"),
        |_| {},
        |store, cx| answer(store, entries(&["b", "d", "c"]), false, false, cx),
    );
    assert_eq!(renders(&work, "QueueEntryRow"), Vec::<usize>::new());
    assert_eq!(queue.titles(), moved);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_drop_between_unread_rows(_cx: &mut TestAppContext) {
    // The context's read gives two of its four entries and fails on the rest.
    let mut queue = QueueWindow::open_with(Vec::new(), Some(Vec::new()), |fake| {
        fake.upcoming = Some(FakeUpcomingAnswer::FailsAfter {
            entries: entries(&["a", "b", "c", "d"]),
            read: 2,
            error: BridgeError::Diagnostic {
                category: BridgeErrorCategory::DatabaseBusy,
                detail: "Test read failure".into(),
            },
        });
    })
    .await;
    assert_eq!(queue.titles(), ["Track a", "Track b"]);
    let second = queue.drag(1, 2);
    let gap_below = |rows: f32| second + point(px(0.), PITCH * rows);
    let drag_to = |queue: &mut QueueWindow, at| {
        queue.window.input.visual.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        queue.settle();
    };
    // Between b and the first unread row, the line shows.
    drag_to(&mut queue, gap_below(1.));
    assert!(queue.shows_drop_line());
    // Between the two unread rows, it does not.
    let end = gap_below(2.);
    drag_to(&mut queue, end);
    assert!(!queue.shows_drop_line());
    queue.drop_counted("drop_between_unread_rows", 0, end);
    assert!(queue.window.calls("reorder_entry").is_empty());
    assert_eq!(queue.titles(), ["Track a", "Track b"]);
    queue.finish();
}

#[gpui::test]
async fn an_entry_dropped_past_a_lane_above_the_screen_keeps_the_rows(_cx: &mut TestAppContext) {
    let up_next: Vec<String> = (0..20).map(|number| format!("u{number}")).collect();
    let up_next: Vec<&str> = up_next.iter().map(String::as_str).collect();
    let upcoming: Vec<String> = (0..40).map(|number| format!("c{number}")).collect();
    let upcoming: Vec<&str> = upcoming.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(entries(&up_next), Some(entries(&upcoming))).await;
    queue.window.app.host.line.hold("reorder_entry");
    let at = queue.drag(1, 2);
    scroll_down(&mut queue, at, 30);
    // A drop over what's playing from moves the entry to the end of Up next,
    // which is above the screen.
    let context_rows = |queue: &mut QueueWindow| {
        let mut titles = queue.titles();
        titles.retain(|title| title.starts_with("Track c"));
        titles
    };
    let before = context_rows(&mut queue);
    assert!(!before.is_empty());
    queue.drop_counted("move_a_row_past_a_lane_above_the_screen", 0, at);
    assert_eq!(queue.window.calls("reorder_entry"), [r#"u0, Below { entry_id: "u19" }"#]);
    assert_eq!(context_rows(&mut queue), before);
    queue.window.app.host.line.release("reorder_entry");
    queue.finish();
}

#[gpui::test]
async fn a_scrolled_queue_keeps_its_rows_as_playback_takes_the_first(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| format!("c{number}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(Vec::new(), Some(entries(&ids))).await;
    // Scroll until the twentieth track is the first on screen.
    let position = queue.row(1).center();
    for _ in 0..30 {
        if queue.titles().first().is_some_and(|title| title == "Track c19") {
            break;
        }
        queue.window.input.visual.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-53.))),
            ..Default::default()
        });
        queue.settle();
    }
    let shown = |queue: &mut QueueWindow| {
        let mut texts = queue.window.input.painted_texts();
        texts.retain(|(words, _)| words.starts_with("Track "));
        texts
    };
    let before = shown(&mut queue);
    assert_eq!(before.first().map(|(words, _)| words.as_str()), Some("Track c19"));
    let (upcoming, rest) = (queue.upcoming.clone(), entries(&ids[1..]));
    queue.counted(
        // Core answers the list's count and its rows.
        answered_input("playback_takes_the_first_upcoming_track", 2),
        |_| upcoming.give(rest),
        |_, _| {},
    );
    assert_eq!(shown(&mut queue), before);
    queue.finish();
}

/// Tracks that the person picked and played are what plays on after Up next.
#[gpui::test]
async fn picked_tracks_play_from_these_tracks(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::unread(Some(entries(&["a", "b"])), |_| {}).await;
    let context =
        BridgePlaybackContext { kind: BridgePlaybackSourceKind::Tracks, source_title: None };
    let status = BridgeQueueStatus {
        context: Some(context),
        is_empty: false,
        ..queue_status_of(false, BridgeRepeatMode::Off)
    };
    let store = queue.store.clone();
    queue.window.app.cx.update(|cx| {
        store.update(cx, |store, cx| store.apply_queue_status(status, cx));
    });
    queue.settle();

    let words = queue.words();
    assert!(words.iter().any(|words| words == "These tracks"), "{words:?}");
    assert_eq!(queue.titles(), ["Track a", "Track b"]);
    queue.finish();
}
