//! History's page: the plays by day, the choice of a person, and what a play
//! does, as the Mac's `HistoryPaneInteractionTests` states them.

use gpui::{Modifiers, TestAppContext};
use std::time::Duration;

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeQueueEntry, BridgeTrackList};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_services::ui_store::SidePaneTab;
use bae_gpui_work_budgets::{
    history_choice, history_chosen_answers, history_menu_line, history_midnight, history_press,
    history_retry, history_zone,
};

use super::{
    history_stage::{
        choose_on_play, give_three, menu, play, three_plays, title, Stage, NOON, OTHER,
    },
    queue_window::{answer, playing},
    side_pane_window::SidePaneWindow,
};

fn titles(numbers: &[usize]) -> Vec<String> {
    numbers.iter().map(|number| title(*number)).collect()
}

#[gpui::test]
async fn history_in_the_persons_menu_lists_the_plays(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;

    assert_eq!(stage.titles(), titles(&[1, 2, 3]));
    let today = stage.words("Today").origin.y;
    let yesterday = stage.words("Yesterday").origin.y;
    let rows = stage.window.input.painted_texts();
    let top = |number: usize| {
        rows.iter().find(|(text, _)| *text == title(number)).expect("the play is drawn").1.origin.y
    };
    assert!(today < top(1) && top(2) < yesterday && yesterday < top(3));
    assert!(stage.shows("Everyone"));
    assert_eq!(stage.window.calls("subscribe_list_count"), ["history None"]);

    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    let read = stage.window.input.read_in_order();
    let names = |role: &str| {
        read.iter()
            .filter(|node| node["aria"]["role"] == role)
            .map(|node| node["aria"]["label"].as_str().expect("a name").to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(names("Button"), ["Everyone"]);
    assert_eq!(names("ListItem"), titles(&[1, 2, 3]));
    stage.finish();
}

#[gpui::test]
async fn a_persons_name_in_the_choice_shows_their_plays(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;

    stage.click_words("Everyone", history_press());
    // The new person's count and rows each draw once.
    // Everyone, First Name, Guest Name, Other Name. The guest's name is also on a row.
    stage.window.counted(history_choice(), |window| window.click("menu-line-2"));

    assert_eq!(stage.titles(), titles(&[3]));
    // The choice's button reads the guest's name.
    stage.control(Role::Popup, "Guest Name");
    let reads = stage.window.calls("subscribe_list_count");
    assert_eq!(reads.last().map(String::as_str), Some("history Some(\"member-2\")"));
    stage.finish();
}

#[gpui::test]
async fn a_quick_second_choice_drops_the_first_ones_answer(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(|history| {
        give_three(history);
        history.give(Some(OTHER), vec![play(4, OTHER, 1, true)], menu(Some(OTHER)));
    })
    .await;
    let line = stage.window.app.host.line.clone();
    let held = ["subscribe_list_count", "subscribe_list_view"];
    for operation in held {
        line.hold(operation);
    }
    let choice = stage.words("Everyone").center();

    // The window cannot settle while the reads are held, so each step runs what
    // is ready and counts its own work.
    for line in ["menu-line-2", "menu-line-3"] {
        // The pointer reaches the choice before the person presses it.
        stage.window.input.visual.simulate_mouse_move(choice, None, Modifiers::none());
        stage.window.app.cx.run_until_parked();
        stage.window.app.take_work();
        stage.window.input.visual.simulate_click(choice, Modifiers::none());
        stage.window.app.cx.run_until_parked();
        stage.check_work(history_press());
        stage.window.input.click(line);
        stage.window.app.cx.run_until_parked();
        stage.check_work(history_menu_line());
        // The plays on screen and their choice stay until new ones arrive.
        assert_eq!(stage.titles(), titles(&[1, 2, 3]));
    }
    for operation in held {
        line.release(operation);
    }
    stage.window.app.settle().unwrap();
    stage.check_work(history_chosen_answers());

    assert_eq!(stage.titles(), titles(&[4]));
    assert!(stage.shows("Other Name"));
    assert!(!stage.shows("Guest Name"));
    let reads = stage.window.calls("subscribe_list_count");
    assert_eq!(reads, ["history None", "history Some(\"member-2\")", "history Some(\"member-3\")"]);
    stage.finish();
}

#[gpui::test]
async fn a_device_without_a_zone_shows_dates_and_no_times(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;
    assert!(stage.shows("Today") && stage.shows("11:59\u{202f}AM"));
    let zone = stage.zone.clone();

    stage.window.app.counted(history_zone(), |app| {
        app.cx.update(|cx| zone.update(cx, |zone, cx| zone.change(None, cx)));
    });

    assert!(!stage.shows("Today") && !stage.shows("11:59\u{202f}AM"));
    assert!(stage.shows("Thursday, January 1, 2026"));
    stage.finish();
}

#[gpui::test]
async fn midnight_changes_today_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;
    assert!(stage.shows("Today") && stage.shows("Yesterday"));
    // A minute and more past the midnight after the noon the stage opens at.
    let past = 12 * 60 * 60 * 1000 + 90_000;
    let now = stage.now.clone();
    stage.window.app.counted(history_midnight(), |app| {
        now.set(NOON + past);
        app.cx.executor().advance_clock(Duration::from_millis(past.unsigned_abs()));
    });

    assert!(!stage.shows("Today"));
    assert!(stage.shows("Yesterday"));
    assert!(stage.shows("Wednesday, December 31, 2025"));
    stage.finish();
}

#[gpui::test]
async fn a_play_above_moves_no_row_on_the_screen(_cx: &mut TestAppContext) {
    let plays = |from: usize| {
        (from..=30).map(|number| play(number, "member-1", 1, number == from)).collect::<Vec<_>>()
    };
    let mut stage = Stage::open(|history| history.give(None, plays(2), menu(None))).await;
    stage.scroll_down(12.);
    let before = stage.placed_titles();
    assert!(!before.iter().any(|(text, _)| *text == title(2)), "{before:?}");

    stage.history.give(None, plays(1), menu(None));
    stage.window.app.settle().unwrap();

    assert_eq!(stage.placed_titles(), before);
    stage.finish();
}

#[gpui::test]
async fn rows_ahead_of_their_count_move_no_row_at_the_end(_cx: &mut TestAppContext) {
    let plays = |from: usize| {
        (from..=30).map(|number| play(number, "member-1", 1, number == from)).collect::<Vec<_>>()
    };
    let mut stage = Stage::open(|history| history.give(None, plays(2), menu(None))).await;
    // Each wheel turn goes as far as the rows the list has measured.
    for _ in 0..30 {
        stage.scroll_down(12.);
    }
    let before = stage.placed_titles();
    assert_eq!(before.last().map(|(text, _)| text.clone()), Some(title(30)), "{before:?}");

    let line = stage.window.app.host.line.clone();
    line.hold("subscribe_list_count");
    stage.history.give(None, plays(1), menu(None));
    stage.window.app.cx.run_until_parked();
    assert!(line.hand_on("subscribe_list_view"), "the rows owe no answer");
    stage.window.app.cx.run_until_parked();
    line.release("subscribe_list_count");
    stage.window.app.settle().unwrap();

    assert_eq!(stage.placed_titles(), before);
    stage.finish();
}

#[gpui::test]
async fn a_play_above_the_first_row_of_the_list_shows_at_the_top(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;
    let mut plays = three_plays();
    plays[0].opens_day = false;
    plays.insert(0, play(4, "member-1", 1, true));

    stage.history.give(None, plays, menu(None));
    stage.window.app.settle().unwrap();

    assert_eq!(stage.titles(), titles(&[4, 1, 2, 3]));
    stage.finish();
}

#[gpui::test]
async fn history_keeps_its_top_play_only_below_its_top(_cx: &mut TestAppContext) {
    let plays: Vec<_> = (1..=200).map(|number| play(number, "member-1", 1, number == 1)).collect();
    let mut stage = Stage::open(|history| history.give(None, plays, menu(None))).await;
    let keeps = |stage: &Stage| {
        let reports = stage.window.calls("history_list_view.set_visible");
        reports.last().is_some_and(|report| report.ends_with(", keeps"))
    };
    assert!(!keeps(&stage));

    stage.scroll_down(12.);
    assert!(keeps(&stage));

    stage.scroll_down(-12.);
    assert!(!keeps(&stage));
    stage.finish();
}

#[gpui::test]
async fn the_page_reads_the_rows_near_the_view(_cx: &mut TestAppContext) {
    let plays: Vec<_> = (1..=200).map(|number| play(number, "member-1", 1, number == 1)).collect();
    let stage = Stage::open(|history| history.give(None, plays, menu(None))).await;

    let moves = stage.window.calls("history_list_view.set_visible");
    let last = moves.last().expect("the page reports the rows it shows");
    let (first, end) = last.split_once(", ").expect("two positions");
    assert_eq!(first, "0");
    assert!(end.parse::<usize>().expect("a position") < 20, "{moves:?}");
    stage.finish();
}

#[gpui::test]
async fn a_failed_first_read_offers_retry(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(|history| {
        give_three(history);
        let busy = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "busy");
        history.fail(Some(busy));
    })
    .await;
    assert!(stage.shows("Could not read your library"));
    assert_eq!(stage.logged.borrow().len(), 1);

    stage.history.fail(None);
    let at = stage.control(Role::Button, "Retry").center();
    stage.point_at(at);
    stage.window.counted(history_retry(), |window| {
        window.visual.simulate_click(at, Modifiers::none());
    });

    assert_eq!(stage.titles(), titles(&[1, 2, 3]));
    stage.finish();
}

/// A read that fails under the plays is reported as it fails. Its failure
/// stands when another read's later one ends, and is not reported again.
#[gpui::test]
async fn a_failure_that_outlasts_a_later_one_is_reported_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;
    let locked = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    let busy = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "busy");
    // Answer one of the open reads, and leave the other's answer owed.
    let answer = |stage: &mut Stage, read: &str| {
        stage.window.app.cx.run_until_parked();
        assert!(stage.window.app.host.line.hand_on(read), "{read} owes no answer");
        stage.window.app.cx.run_until_parked();
    };

    stage.history.fail(Some(locked.clone()));
    stage.history.fail_count(Some(busy.clone()));
    stage.history.give(None, three_plays(), menu(None));
    answer(&mut stage, "subscribe_list_view");
    answer(&mut stage, "subscribe_list_count");
    assert_eq!(stage.reported.take(), [locked.to_string(), busy.to_string()]);

    stage.history.fail(None);
    stage.history.fail_count(None);
    stage.history.give(None, three_plays(), menu(None));
    answer(&mut stage, "subscribe_list_count");

    assert_eq!(stage.reported.take(), Vec::<String>::new());
    assert_eq!(stage.titles(), titles(&[1, 2, 3]));
    stage.window.app.settle().unwrap();
    stage.finish();
}

#[gpui::test]
async fn double_click_opens_the_tracks_album(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;
    let at = stage.words(&title(1)).center();

    stage.double_click(at);

    expect_album(&mut stage, 1);
    stage.finish();
}

#[gpui::test]
async fn go_to_album_in_the_menu_opens_the_tracks_album(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;

    // Play, Play next, Add to queue, a divider, Credits, Save as…, a divider.
    stage.choose(1, "menu-line-7");

    expect_album(&mut stage, 1);
    stage.finish();
}

fn expect_album(stage: &mut Stage, number: usize) {
    let ui = stage.ui.clone();
    let request = stage.window.app.cx.read(|cx| ui.read(cx).album_request());
    let request = request.expect("the album is shown");
    assert_eq!(request.album_id, format!("album-{number}"));
    assert_eq!(request.chosen_release_id, Some(format!("release-{number}")));
    assert_eq!(request.track_id, Some(format!("track-{number}")));
}

#[gpui::test]
async fn play_in_the_menu_plays_the_track(_cx: &mut TestAppContext) {
    let mut stage = Stage::open_with_bar(give_three).await;

    stage.choose(2, "menu-line-0");

    assert_eq!(stage.window.calls("play_release"), [r#"release-2, Some("track-2"), false"#]);
    // Core says the track plays.
    let store = stage.playback.clone();
    stage.window.app.cx.update(|cx| {
        store.update(cx, |store, cx| store.apply(playing(&title(2)), cx));
    });
    stage.window.app.settle().unwrap();
    let painted = stage.window.input.painted_elements();
    let now_playing = format!("Now playing, {} by ", title(2));
    assert!(
        painted
            .iter()
            .any(|(role, label, _)| *role == Role::Button && label.starts_with(&now_playing)),
        "{painted:?}"
    );
    stage.finish();
}

#[gpui::test]
async fn play_next_in_the_menu_puts_the_track_first(_cx: &mut TestAppContext) {
    queue_from_history("menu-line-1", "add_picked_next", true).await;
}

#[gpui::test]
async fn add_to_queue_in_the_menu_puts_the_track_last(_cx: &mut TestAppContext) {
    queue_from_history("menu-line-2", "add_picked_to_queue", false).await;
}

/// Choose `line` on the newest play, beside an Up next that has one track: core gets the call
/// `name`, and Up next then lists the play's track first or last, as `at_front` says.
async fn queue_from_history(line: &'static str, name: &str, at_front: bool) {
    let mut window = SidePaneWindow::open(SidePaneTab::History, give_three).await;
    let plays = three_plays();
    let entry = |id: &str, number: usize| BridgeQueueEntry {
        entry_id: id.into(),
        track: plays[number].track.clone(),
    };
    let (added, existing) = (entry("added", 0), entry("existing", 2));
    let store = window.store.clone();
    let up_next = |window: &mut SidePaneWindow, entries: Vec<BridgeQueueEntry>| {
        window.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| answer(store, entries, false, false, cx));
        });
        window.settle();
    };
    up_next(&mut window, vec![existing.clone()]);

    choose_on_play(&mut window.window, 1, line);

    let call = format!("{:?}, {:?}", BridgeTrackList::Release, ["track-1"]);
    assert_eq!(window.window.calls(name), [call]);
    // Core says Up next has the track.
    let entries = if at_front { [added, existing] } else { [existing, added] };
    let listed: Vec<_> = entries.iter().map(|entry| entry.track.display.title.clone()).collect();
    up_next(&mut window, entries.into());
    let ui = window.ui.clone();
    window.window.app.cx.update(|cx| {
        ui.update(cx, |ui, cx| ui.open_side_pane(SidePaneTab::Queue, cx));
    });
    window.settle();
    let shown = window.window.input.placed_texts("Track Title ");
    assert_eq!(shown.into_iter().map(|(title, _)| title).collect::<Vec<_>>(), listed);
    window.finish();
}

#[gpui::test]
async fn picked_plays_act_in_the_history_of_the_shown_person(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(give_three).await;
    for number in [1, 3] {
        stage.pick(&title(number));
    }

    stage.choose(3, "menu-line-0");

    let list = BridgeTrackList::History { member: None };
    let picked = format!("{list:?}, {:?}", ["track-1", "track-3"]);
    assert_eq!(stage.window.calls("play_picked_tracks"), [picked]);
    stage.finish();
}
