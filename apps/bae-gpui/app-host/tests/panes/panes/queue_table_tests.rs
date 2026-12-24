//! The queue's table: the Mac's `QueueTableTests`.

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use gpui::{point, px, TestAppContext};

use super::queue_window::{answer, entries, entry, QueueWindow};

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
    assert_eq!(queue.window.calls("reorder_entry"), ["a, Manual, 1"]);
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
    let queue = QueueWindow::open(Vec::new(), Some(upcoming)).await;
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
    let end = queue.drag(1, 2);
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
    assert_eq!(queue.window.calls("reorder_entry"), ["a again, Manual, 0"]);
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
    queue.drop_tracks(point(row.center().x, row.top() + px(2.)));
    assert_eq!(queue.window.calls("insert_in_queue"), [r#"["x", "y"], 1"#]);
    queue.finish();
}

#[gpui::test]
async fn tracks_from_elsewhere_go_into_an_empty_queue(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.drop_tracks(point(px(100.), px(100.)));
    assert_eq!(queue.window.calls("insert_in_queue"), [r#"["x", "y"], 0"#]);
    queue.finish();
}
