//! What a person does in the queue: the Mac's `QueueInteractionTests`.

use bae_gpui_work_budgets::answered_input;
use gpui::{point, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext};

use super::queue_window::{answer, entries, playing, renders, QueueWindow};

const UP_NEXT: [&str; 3] = ["m1", "m2", "m3"];
const UPCOMING: [&str; 2] = ["c3", "c4"];
/// The title of the track that plays as a lane is cleared or shuffled.
const CURRENT: &str = "Current song";

/// The entry's row in the queue's menu or under a double click, after which its
/// track plays and Up next is empty.
async fn play_entry(perform: impl FnOnce(&mut QueueWindow)) {
    let mut queue = QueueWindow::open(entries(&["m1"]), None).await;
    perform(&mut queue);
    assert_eq!(queue.window.calls("skip_to_entry"), ["m1"]);
    let store = queue.store.clone();
    queue.window.app.cx.update(|cx| {
        store.update(cx, |store, cx| {
            store.apply(playing("Track m1"), cx);
            answer(store, Vec::new(), false, false, cx);
        })
    });
    queue.settle();
    // The card shows the track, and no row does.
    assert_eq!(queue.titles(), ["Track m1"]);
    assert!(queue.words().contains(&"No tracks in the queue".into()));
    queue.finish();
}

#[gpui::test]
async fn play_queued_entry_shows_it_now_playing(_cx: &mut TestAppContext) {
    play_entry(|queue| {
        queue.open_menu(1);
        queue.window.input.shortcut("down");
        queue.settle();
        queue.counted(answered_input("play_queued_entry", 0), |w| w.shortcut("enter"), |_, _| {});
    })
    .await;
}

#[gpui::test]
async fn double_click_queued_entry_shows_it_now_playing(_cx: &mut TestAppContext) {
    play_entry(|queue| {
        queue.point_at(1);
        let position = queue.row(1).center();
        let (button, modifiers) = (MouseButton::Left, Modifiers::none());
        queue.counted(
            answered_input("play_queued_entry_by_double_click", 0),
            |window| {
                let down = MouseDownEvent {
                    button,
                    position,
                    modifiers,
                    click_count: 2,
                    first_mouse: false,
                };
                window.visual.simulate_event(down);
                let up = MouseUpEvent { button, position, modifiers, click_count: 2 };
                window.visual.simulate_event(up);
            },
            |_, _| {},
        );
    })
    .await;
}

/// Take the second of three entries out with `perform`, core's lane losing it
/// before the write returns.
async fn remove_entry(perform: impl FnOnce(&mut QueueWindow)) {
    let mut queue = QueueWindow::open(entries(&UP_NEXT), None).await;
    queue.window.app.host.line.hold("remove_entry");
    perform(&mut queue);
    assert_eq!(queue.window.calls("remove_entry"), ["m2"]);
    queue.status(entries(&["m1", "m3"]), false);
    queue.window.app.host.line.release("remove_entry");
    queue.settle();
    assert_eq!(queue.titles(), ["Track m1", "Track m3"]);
    queue.finish();
}

#[gpui::test]
async fn remove_queued_entry_leaves_the_other_entries(_cx: &mut TestAppContext) {
    remove_entry(|queue| {
        queue.open_menu(2);
        queue.window.input.shortcut("up");
        queue.settle();
        queue.counted(answered_input("remove_queued_entry", 1), |w| w.shortcut("enter"), |_, _| {});
    })
    .await;
}

#[gpui::test]
async fn remove_hovered_entry_leaves_the_other_entries(_cx: &mut TestAppContext) {
    remove_entry(|queue| {
        assert!(queue.button("Remove from queue").is_none());
        queue.point_at(2);
        let at = queue.button("Remove from queue").expect("the row under the pointer has Remove");
        queue.counted(
            answered_input("remove_hovered_queue_entry", 1),
            |window| window.visual.simulate_click(at, Modifiers::none()),
            |_, _| {},
        );
    })
    .await;
}

async fn clear_lane(up_next: bool) {
    let mut queue = QueueWindow::open(entries(&UP_NEXT), Some(entries(&UPCOMING))).await;
    queue.plays(CURRENT);
    let (label, budget, call) = if up_next {
        ("Clear up next", "clear_up_next", "clear_up_next")
    } else {
        ("Clear playing from", "clear_playing_from", "clear_playing_from")
    };
    let at = queue.button(label).expect("the lane offers Clear");
    let (left, has_context) = if up_next { (Vec::new(), true) } else { (entries(&UP_NEXT), false) };
    queue.counted(
        answered_input(budget, 1),
        |window| window.visual.simulate_click(at, Modifiers::none()),
        move |store, cx| answer(store, left, has_context, false, cx),
    );
    assert_eq!(queue.window.calls(call).len(), 1);
    let expected = if up_next {
        vec![CURRENT, "Track c3", "Track c4"]
    } else {
        vec![CURRENT, "Track m1", "Track m2", "Track m3"]
    };
    let shown: Vec<_> =
        queue.words().into_iter().filter(|w| w.starts_with("Track ") || w == CURRENT).collect();
    assert_eq!(shown, expected);
    queue.finish();
}

#[gpui::test]
async fn clear_up_next_leaves_playing_from(_cx: &mut TestAppContext) {
    clear_lane(true).await;
}

#[gpui::test]
async fn clear_playing_from_leaves_up_next(_cx: &mut TestAppContext) {
    clear_lane(false).await;
}

/// Turn shuffle from `shuffled` to its other setting with the context's toggle.
async fn shuffle(shuffled: bool) {
    let mut queue = QueueWindow::open(entries(&UP_NEXT), Some(entries(&UPCOMING))).await;
    if shuffled {
        let store = queue.store.clone();
        queue.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| answer(store, entries(&UP_NEXT), true, true, cx))
        });
        queue.settle();
    }
    queue.plays(CURRENT);
    let (label, budget) = if shuffled {
        ("Turn off shuffle", "turn_off_queue_shuffle")
    } else {
        ("Shuffle", "turn_on_queue_shuffle")
    };
    let at = queue.button(label).expect("the context lane offers shuffle");
    queue.counted(
        // The status shows first, then the other order's rows.
        answered_input(budget, 2),
        |window| window.visual.simulate_click(at, Modifiers::none()),
        move |store, cx| answer(store, entries(&UP_NEXT), true, !shuffled, cx),
    );
    assert_eq!(queue.window.calls("set_shuffle"), [(!shuffled).to_string()]);
    let upcoming: [&str; 2] =
        if shuffled { ["Track c3", "Track c4"] } else { ["Track c4", "Track c3"] };
    // The playing track stays, and so does Up next.
    assert!(queue.words().contains(&CURRENT.into()), "{:?}", queue.words());
    assert_eq!(queue.titles()[..UP_NEXT.len()], ["Track m1", "Track m2", "Track m3"]);
    assert_eq!(queue.titles()[UP_NEXT.len()..], upcoming);
    let toggle = if shuffled { "Shuffle" } else { "Turn off shuffle" };
    assert!(queue.button(toggle).is_some());
    queue.finish();
}

#[gpui::test]
async fn shuffle_shows_shuffled_upcoming_tracks(_cx: &mut TestAppContext) {
    shuffle(false).await;
}

#[gpui::test]
async fn turn_off_shuffle_restores_upcoming_order(_cx: &mut TestAppContext) {
    shuffle(true).await;
}

#[gpui::test]
async fn drag_queued_entry_moves_it_to_the_drop_gap(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&UP_NEXT), None).await;
    queue.window.app.host.line.hold("reorder_entry");
    let end = queue.drag(1, 3);
    assert!(queue.window.calls("reorder_entry").is_empty());
    queue.drop_counted("reorder_queued_entry", 0, end);
    let moved = ["Track m2", "Track m1", "Track m3"];
    assert_eq!(queue.titles(), moved);
    assert_eq!(
        queue.window.calls("reorder_entry"),
        [r#"m1, Between { above: "m2", below: "m3" }"#]
    );
    // Core's rows arrive before its write returns. The rows show the same entries
    // in the same places, so neither those nor the write's answer renders one
    // again. Reading the titles draws the whole window, which is counted apart.
    queue.window.app.take_work();
    queue.status(entries(&["m2", "m1", "m3"]), false);
    let arrived = queue.window.app.take_work();
    assert_eq!(renders(&arrived, "QueueEntryRow"), Vec::<usize>::new());
    assert_eq!(queue.titles(), moved);
    queue.window.app.take_work();
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    let returned = queue.window.app.take_work();
    assert_eq!(renders(&returned, "QueueEntryRow"), Vec::<usize>::new());
    assert_eq!(queue.titles(), moved);
    queue.finish();
}

#[gpui::test]
async fn drag_upcoming_entry_past_the_read_rows_moves_it_to_the_drop_gap(_cx: &mut TestAppContext) {
    let ids: Vec<String> = (0..60).map(|number| format!("c{number}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut queue = QueueWindow::open(Vec::new(), Some(entries(&ids))).await;
    queue.window.app.host.line.hold("reorder_entry");
    // The first entry, under the context's heading.
    let old_place = queue.row(1);
    let at = queue.drag(1, 2);
    // The list reads a screen of rows above the ones on screen.
    let past_the_read_rows = |queue: &QueueWindow| {
        queue.window.calls("upcoming.set_visible").last().is_some_and(|window| {
            let rows = window.split(", ").map(|row| row.parse::<usize>().expect("a row number"));
            let rows: Vec<_> = rows.collect();
            rows[0] > rows[1] - rows[0] + 1
        })
    };
    let mut turns = 0;
    while turns < 30 && !past_the_read_rows(&queue) {
        queue.window.input.wheel(at, point(0., -10.));
        queue.settle();
        turns += 1;
    }
    assert!(past_the_read_rows(&queue), "the entry's old place is past the read rows");
    // The pointer moves to the gap above a row on screen, under two others.
    let texts = queue.window.input.painted_texts();
    let mut tops: Vec<_> = texts
        .into_iter()
        .filter(|(words, _)| words.starts_with("Track ") && words != "Track c0")
        .map(|(_, bounds)| bounds.top())
        .collect();
    tops.sort_by(|a, b| a.partial_cmp(b).expect("a painted place"));
    let end = point(at.x, tops[2]);
    queue.window.input.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    queue.settle();
    let before = queue.titles();
    // Core answers the read of the rows that the drop brings on screen.
    queue.drop_counted("reorder_upcoming_entry_past_the_read_rows", 1, end);
    let calls = queue.window.calls("reorder_entry");
    let [call] = calls.as_slice() else { panic!("one move: {calls:?}") };
    assert!(call.starts_with("c0, Between { above: "), "{call}");
    let above = call.split('"').nth(1).expect("the entry above the gap");
    let moved = queue.titles();
    let gap = moved.iter().position(|title| title == "Track c0").expect("the moved row shows");
    let mut expected: Vec<_> =
        before.iter().filter(|title| *title != "Track c0").cloned().collect();
    expected.insert(gap, "Track c0".into());
    expected.truncate(moved.len());
    assert_eq!(moved, expected);
    // Back at the top with the write held, the entry's old place shows a placeholder.
    let back = 10. * turns as f32;
    queue.window.input.wheel(at, point(0., back));
    queue.settle();
    assert!(queue.shows_placeholder_in(old_place));
    assert!(!queue.titles().contains(&"Track c0".to_string()), "{:?}", queue.titles());
    queue.window.input.wheel(at, point(0., -back));
    queue.settle();
    // The rows around the gap, which core's rows must leave as they are.
    let moved = queue.titles();
    assert!(moved.contains(&"Track c0".to_string()), "{moved:?}");
    // Core's rows arrive in the new order before its write returns.
    let mut order = ids.clone();
    let entry = order.remove(0);
    let to = order.iter().position(|id| *id == above).expect("an entry of the lane") + 1;
    order.insert(to, entry);
    queue.upcoming.give(entries(&order));
    queue.settle();
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), moved);
    queue.finish();
}
