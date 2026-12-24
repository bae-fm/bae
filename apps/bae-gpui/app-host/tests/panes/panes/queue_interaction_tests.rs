//! What a person does in the queue: the Mac's `QueueInteractionTests`.

use bae_gpui_work_budgets::answered_input;
use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext};

use super::queue_window::{answer, entries, playing, QueueWindow};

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
    queue.counted(
        answered_input("reorder_queued_entry", 0),
        |window| window.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none()),
        |_, _| {},
    );
    let moved = ["Track m2", "Track m1", "Track m3"];
    assert_eq!(queue.titles(), moved);
    assert_eq!(queue.window.calls("reorder_entry"), ["m1, Manual, 1"]);
    // Core's rows arrive before its write returns.
    queue.status(entries(&["m2", "m1", "m3"]), false);
    assert_eq!(queue.titles(), moved);
    queue.window.app.host.line.release("reorder_entry");
    queue.settle();
    assert_eq!(queue.titles(), moved);
    queue.finish();
}
