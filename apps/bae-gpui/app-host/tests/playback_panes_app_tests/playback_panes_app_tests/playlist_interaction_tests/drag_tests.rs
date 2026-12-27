//! Drags on a playlist's page and list: an entry moved to a new place, and tracks dropped in.

use bae_gpui_work_budgets::playlist_drag_step;

use super::*;

#[gpui::test]
async fn dragging_an_entry_draws_its_new_place_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.answer_entries("playlist-1", Some(one_track_thrice([1, 2, 3])));
    stage.settle();
    let line = stage.window.app.host.line.clone();
    line.hold("move_entry");
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    assert!(stage.marks_a_place());
    // The dragged copy hangs the entry's number, as its row does.
    assert_eq!(stage.window.times_painted("3"), 2, "{:?}", stage.words());
    assert!(stage.calls("move_entry").is_empty());
    stage.release("Drop it", above_the_first, 0);
    assert_eq!(
        stage.calls("move_entry"),
        [r#"playlist-1, position-3, Beside { place: Before { position_id: "position-1" } }"#]
    );
    assert!(stage.order([ENTRIES[2], ENTRIES[0], ENTRIES[1]]), "{:?}", stage.words());
    assert!(!stage.numbered("1") && !stage.numbered("2"), "{:?}", stage.words());
    assert!(!stage.marks_a_place());
    stage.move_returns([3, 1, 2]);
    assert!(stage.numbered("1") && stage.numbered("2"), "{:?}", stage.words());

    // The entry that is now first goes back below the last one.
    line.hold("move_entry");
    let below_the_last = stage.quarter(ENTRIES[1], 3.);
    stage.drag("Drag the first entry below the last", ENTRIES[2], below_the_last);
    stage.release("Drop it", below_the_last, 0);
    assert_eq!(
        stage.calls("move_entry")[1..],
        [r#"playlist-1, position-3, Beside { place: After { position_id: "position-2" } }"#]
    );
    assert!(stage.order(ENTRIES), "{:?}", stage.words());
    stage.move_returns([1, 2, 3]);
    stage.finish();
}

#[gpui::test]
async fn dropping_an_entry_beside_its_own_place_writes_nothing(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_third = stage.quarter(ENTRIES[2], 1.);
    stage.drag("Drag the second entry onto its own place", ENTRIES[1], above_the_third);
    assert!(!stage.marks_a_place());
    stage.release("Drop it", above_the_third, 0);
    assert!(stage.calls("move_entry").is_empty());
    assert!(stage.order(ENTRIES));
    stage.finish();
}

#[gpui::test]
async fn an_entry_dropped_outside_the_page_stays(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let outside = point(stage.bounds(ENTRIES[0]).center().x, px(4.));
    stage.drag("Drag the third entry off the page", ENTRIES[2], outside);
    assert!(!stage.marks_a_place());
    stage.release("Drop it", outside, 0);
    assert!(stage.calls("move_entry").is_empty());
    assert!(stage.order(ENTRIES) && stage.numbered("3"));
    stage.finish();
}

#[gpui::test]
async fn a_move_that_fails_puts_the_row_back(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| {
        library.playlist_write = Some(Err(busy()));
    })
    .await;
    stage.click(playlist_open("Open a playlist"), OWN);
    let line = stage.window.app.host.line.clone();
    line.hold("move_entry");
    let below_the_third = stage.quarter(ENTRIES[2], 3.);
    stage.drag("Drag the first entry below the third", ENTRIES[0], below_the_third);
    stage.release("Drop it", below_the_third, 0);
    assert!(stage.order([ENTRIES[1], ENTRIES[2], ENTRIES[0]]));
    stage.window.counted(playlist_command("The write fails"), |_| line.release("move_entry"));
    assert!(stage.order(ENTRIES), "{:?}", stage.words());
    assert!(stage.shown_error().is_some());
    stage.finish();
}

#[gpui::test]
async fn a_read_that_fails_during_a_move_takes_the_rows_away(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let line = stage.window.app.host.line.clone();
    line.hold("move_entry");
    let below_the_third = stage.quarter(ENTRIES[2], 3.);
    stage.drag("Drag the first entry below the third", ENTRIES[0], below_the_third);
    stage.release("Drop it", below_the_third, 0);
    stage.reads.fail_entries("playlist-1", busy());
    stage.settle();
    assert!(ENTRIES.iter().all(|entry| !stage.shows(entry)), "{:?}", stage.words());
    line.release("move_entry");
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn a_header_read_that_fails_during_a_drag_ends_the_drag(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    assert!(stage.marks_a_place());
    assert_eq!(stage.window.times_painted("3"), 2, "{:?}", stage.words());
    stage.reads.fail_head("playlist-1", busy());
    stage.settle();
    // The rows, the line and the dragged copy are gone.
    assert_eq!(stage.window.times_painted("3"), 0, "{:?}", stage.words());
    assert!(!stage.marks_a_place());
    stage.release("Drop it", above_the_first, 0);
    assert!(stage.calls("move_entry").is_empty());
    // The page shows again with no copy, no line and no lifted row.
    stage.reads.answer_head("playlist-1", Some(page(card(1, BridgeSharing::Private), true).head));
    stage.settle();
    assert_eq!(stage.window.times_painted("3"), 1, "{:?}", stage.words());
    assert!(!stage.marks_a_place() && !stage.lifts_a_row());
    assert!(stage.order(ENTRIES), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_that_stops_being_yours_mid_drag_takes_no_drop(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    assert!(stage.marks_a_place() && stage.lifts_a_row());
    assert_eq!(stage.window.times_painted("3"), 2, "{:?}", stage.words());
    stage.reads.answer_head("playlist-1", Some(page(card(1, BridgeSharing::Private), false).head));
    stage.settle();
    // The drag is over: no line, no copy of the entry, and its row back in place.
    assert!(!stage.marks_a_place());
    assert_eq!(stage.window.times_painted("3"), 1, "{:?}", stage.words());
    assert!(!stage.lifts_a_row());
    stage.release("Drop it", above_the_first, 0);
    assert!(stage.calls("move_entry").is_empty());
    assert!(stage.order(ENTRIES));
    stage.finish();
}

#[gpui::test]
async fn a_dragged_entry_that_left_the_page_goes_when_the_playlist_stops_being_yours(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::page(OWN).await;
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    stage.reads.answer_entries("playlist-1", Some(vec![entry(1), entry(2)]));
    stage.settle();
    // The row is gone, so the dragged copy alone hangs the number.
    assert_eq!(stage.window.times_painted("3"), 1, "{:?}", stage.words());
    stage.reads.answer_head("playlist-1", Some(page(card(1, BridgeSharing::Private), false).head));
    stage.settle();
    assert_eq!(stage.window.times_painted("3"), 0, "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_dragged_entry_goes_when_its_playlist_is_deleted(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    assert_eq!(stage.window.times_painted("3"), 2, "{:?}", stage.words());
    stage.reads.answer_head("playlist-1", None);
    stage.reads.answer_entries("playlist-1", None);
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert_eq!(stage.window.times_painted("3"), 0, "{:?}", stage.words());
    stage.release("Drop it", above_the_first, 0);
    assert!(stage.calls("move_entry").is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_dragged_entry_goes_when_the_read_of_the_entries_fails(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    assert_eq!(stage.window.times_painted("3"), 2, "{:?}", stage.words());
    stage.reads.fail_entries("playlist-1", busy());
    stage.settle();
    assert_eq!(stage.window.times_painted("3"), 0, "{:?}", stage.words());
    assert!(!stage.marks_a_place());
    stage.release("Drop it", above_the_first, 0);
    assert!(stage.calls("move_entry").is_empty());
    stage.finish();
}

#[gpui::test]
async fn tracks_dropped_between_entries_are_added_there(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let line = stage.window.app.host.line.clone();
    line.hold("insert_tracks");
    let below_the_first = stage.quarter(ENTRIES[0], 3.);
    stage.drag("Drag tracks below the first entry", "tracks-elsewhere", below_the_first);
    assert!(stage.marks_a_place());
    stage.release("Drop them", below_the_first, 1);
    assert_eq!(
        stage.calls("insert_tracks"),
        [
            r#"playlist-1, ["track-7", "track-8"], Beside { place: After { position_id: "position-1" } }"#
        ]
    );
    // The line stays where the tracks go until the write returns.
    assert!(stage.marks_a_place());
    stage.window.counted(playlist_command("The write returns"), |_| line.release("insert_tracks"));
    assert!(!stage.marks_a_place());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_that_stops_being_yours_mid_drag_takes_no_tracks(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let below_the_first = stage.quarter(ENTRIES[0], 3.);
    stage.drag("Drag tracks below the first entry", "tracks-elsewhere", below_the_first);
    assert!(stage.marks_a_place());
    stage.reads.answer_head("playlist-1", Some(page(card(1, BridgeSharing::Private), false).head));
    stage.settle();
    assert!(!stage.marks_a_place());
    let below_the_second = stage.quarter(ENTRIES[1], 3.);
    stage.window.counted(playlist_drag_step(), |window| {
        let none = Modifiers::none();
        window.visual.simulate_mouse_move(below_the_second, MouseButton::Left, none);
    });
    assert!(!stage.marks_a_place());
    stage.release("Drop them", below_the_second, 0);
    assert!(stage.calls("insert_tracks").is_empty());
    assert!(stage.order(ENTRIES));
    stage.finish();
}

#[gpui::test]
async fn tracks_dropped_on_an_empty_playlist_start_it(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| {
        let pages = Arc::get_mut(&mut library.playlists.pages).expect("no read shares the pages");
        let own = pages.get_mut("playlist-1").expect("the person's playlist has a page");
        own.entries.clear();
        own.head.empty = true;
    })
    .await;
    stage.click(playlist_open("Open a playlist"), OWN);
    let under_the_head = point(stage.bounds("playlist-options").left(), px(400.));
    stage.drag("Drag tracks onto the empty playlist", "tracks-elsewhere", under_the_head);
    assert!(stage.marks_a_place());
    stage.release("Drop them", under_the_head, 1);
    assert_eq!(stage.calls("insert_tracks"), [r#"playlist-1, ["track-7", "track-8"], Start"#]);
    stage.finish();
}

#[gpui::test]
async fn another_persons_playlist_takes_no_tracks(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(THEIRS).await;
    let below_the_first = stage.quarter(ENTRIES[0], 3.);
    stage.drag("Drag tracks below the first entry", "tracks-elsewhere", below_the_first);
    assert!(!stage.marks_a_place());
    stage.release("Drop them", below_the_first, 0);
    assert!(stage.calls("insert_tracks").is_empty());
    stage.finish();
}

#[gpui::test]
async fn tracks_dropped_on_a_playlists_row_go_to_its_end(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    let row = stage.bounds(OWN).center();
    stage.drag("Drag tracks onto a playlist", "tracks-elsewhere", row);
    // The playlist's row alone is marked, until the drop.
    assert!(stage.bounds("row-drop-mark").contains(&row));
    stage.release("Drop them", row, 1);
    assert!(!stage.shows("row-drop-mark"));
    assert_eq!(stage.calls("append_tracks"), [r#"playlist-1, ["track-7", "track-8"]"#]);
    let theirs = stage.bounds(THEIRS).center();
    stage.drag("Drag tracks onto another person's playlist", "tracks-elsewhere", theirs);
    assert!(!stage.shows("row-drop-mark"));
    stage.release("Drop them", theirs, 0);
    assert_eq!(stage.calls("append_tracks").len(), 1);
    stage.finish();
}
