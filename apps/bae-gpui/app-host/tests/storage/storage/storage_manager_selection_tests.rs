use std::sync::Arc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeError, BridgeErrorCategory, BridgeStorageFilter, BridgeStorageRow,
    BridgeStorageSelection,
};
use bae_gpui_fake_core::Answers;
use bae_gpui_storage_manager::{table_row_height, GpuiStorageWindow};
use bae_gpui_work_budgets::{storage_manager_arrow, storage_manager_menu_key, WorkBudget};
use gpui::{
    Bounds, InputEvent, KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, Pixels,
    ScrollDelta, ScrollEvent, TestAppContext,
};

use super::{
    inspector_window::select_file,
    window_stage::{answered, hand_on, id, rows, ListedRows, WindowStage},
};

/// Click the row of `album` with `modifiers`, handing on the selection's answer of
/// `selected`, within a budget of `answers` separate visible answers.
fn click(
    stage: &mut WindowStage,
    album: &str,
    modifiers: Modifiers,
    selected: &[usize],
    answers: usize,
) {
    stage.click_release(album, modifiers, answered(selected), answers);
}

/// The window with its inspector open.
async fn inspecting() -> WindowStage {
    let mut stage = WindowStage::open().await;
    show_inspector(&mut stage);
    stage
}

/// Open the inspector of `stage`, which then reads each sole release selected.
fn show_inspector(stage: &mut WindowStage) {
    stage.window.input("Show the inspector", |input| input.click("storage-inspector"));
    stage.inspecting = true;
}

#[gpui::test]
async fn clicks_release(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;

    click(&mut stage, "Album 02", Modifiers::none(), &[2], 3);

    let selected = stage.calls("storage_selection.set_selected");
    assert_eq!(selected.last().map(String::as_str), Some(r#"["rel-row-2"]"#));
    let inspected = stage.calls("subscribe_storage_inspector.set_request");
    assert_eq!(inspected.last().map(String::as_str), Some(r#""rel-row-2""#));
    stage.point_of("rel-row-2.flac");
    assert_eq!(stage.selected_rows(), [1]);
    stage.finish();
}

#[gpui::test]
async fn another_click_takes_the_inspector_to_the_next_release(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 3);
    let at = stage.point_of("Album 02");
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let reason = "The press, the release, the selection, the release and its files, and the \
                  test's two reads of what is painted";
    let budget = WorkBudget::discrete("Click another release with the inspector open")
        .allow_draws(6, reason);
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, Modifiers::none(), 1);
        input.visual.run_until_parked();
        // Core owes the answer about the release clicked, and the inspector keeps the other.
        let painted = input.painted_words();
        assert!(!painted.iter().any(|words| words == "Select a release"), "{painted:?}");
        assert!(painted.iter().any(|words| words == "rel-row-1.flac"), "{painted:?}");
        storage.selection_read().owe(Ok(answered(&[2])));
        hand_on(input, &line);
        // Core owes the release the selection now names, and the inspector still keeps the other.
        let painted = input.painted_words();
        assert!(painted.iter().any(|words| words == "rel-row-1.flac"), "{painted:?}");
        WindowStage::owe_inspector(&storage, id(2));
    });

    stage.point_of("rel-row-2.flac");
    let inspected = stage.calls("subscribe_storage_inspector.set_request");
    assert_eq!(inspected, [r#""rel-row-1""#, r#""rel-row-2""#]);
    stage.finish();
}

#[gpui::test]
async fn a_release_that_cannot_be_read_empties_the_inspector(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 3);
    let at = stage.point_of("Album 02");
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Click a release that cannot be read")
        .allow_draws(6, "The press, the release, the selection, the failure and its alert");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, Modifiers::none(), 1);
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(answered(&[2])));
        hand_on(input, &line);
        let failure = BridgeError::diagnostic(BridgeErrorCategory::Database, "The read failed");
        storage.inspector_read().owe(Err(failure));
    });

    let painted = stage.window.input.painted_words();
    assert!(!painted.iter().any(|words| words == "rel-row-1.flac"), "{painted:?}");
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    assert!(stage.window.input.alert_message().is_some());
    stage.finish();
}

#[gpui::test]
async fn command_clicks_release(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 3);

    click(&mut stage, "Album 03", Modifiers { control: true, ..Modifiers::none() }, &[2, 3], 2);

    let selected = stage.calls("storage_selection.set_selected");
    assert_eq!(selected.last().map(String::as_str), Some(r#"["rel-row-2", "rel-row-3"]"#));
    stage.point_of("Select a release");
    assert_eq!(stage.selected_rows(), [1, 2]);
    stage.finish();
}

#[gpui::test]
async fn selection_answer_for_rows_no_longer_selected_offers_no_action(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let at = stage.point_of("Album 01");
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Open a menu before core answers")
        .allow_draws(7, "The click, the press, the release, the selection and the menu's lines");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, Modifiers::none(), 1);
        input.visual.run_until_parked();
        input.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        input.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        input.visual.run_until_parked();
        // An answer about another selection.
        storage.selection_read().owe(Ok(answered(&[2])));
        hand_on(input, &line);
        let painted = input.painted_words();
        assert!(!painted.iter().any(|words| words == "Move to cloud"), "{painted:?}");
        storage.selection_read().owe(Ok(answered(&[1])));
        // The fake waits for no first answer after the stale one, so the test hands this on.
        hand_on(input, &line);
    });
    stage.point_of("Move to cloud");
    stage.finish();
}

/// Press `keys` over the table, handing on the selection's answer of `selected`, within a
/// budget of `answers` separate visible answers.
fn keys(stage: &mut WindowStage, keys: &str, selected: &[usize], answers: usize) {
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Select with the keyboard")
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
    stage.window.counted(budget, |input| {
        input.shortcut(keys);
        hand_on(input, &line);
        storage.selection_read().owe(Ok(answered(selected)));
    });
}

/// Press the arrow `key`, handing on core's answer of where it goes and then the selection's
/// answer of `selected`.
fn arrow(stage: &mut WindowStage, key: &str, selected: &[usize]) {
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let inspecting = stage.inspecting;
    let budget = storage_manager_arrow("Move the selection with an arrow key");
    stage.window.counted(budget, |input| {
        input.shortcut(key);
        hand_on(input, &line);
        storage.selection_read().owe(Ok(answered(selected)));
        // The inspector asks about a sole release once the selection's answer names it.
        hand_on(input, &line);
        if let (true, [release]) = (inspecting, selected) {
            WindowStage::owe_inspector(&storage, id(*release));
        }
    });
}

/// Core's answer to where an arrow key goes, which a test holds until it hands it on.
const BESIDE: &str = "storage_release_beside";

/// Core's answer to a Shift-click's range, which a test holds until it hands it on.
const RANGE: &str = "storage_ids_between";

/// Core's answer to each Shift arrow press, which a test holds until it hands it on.
const EXTENSION: &str = "storage_extend_beside";

/// Press `keys` while core holds what they wait for, which changes no selection.
fn press_while_held(stage: &mut WindowStage, keys: &str) {
    let line = stage.window.app.host.line.clone();
    let budget = storage_manager_arrow("Press an arrow key while core reads");
    stage.window.counted(budget, |input| {
        input.shortcut(keys);
        hand_on(input, &line);
    });
}

/// Click the row of `album` with `modifiers` while core holds what the click waits for, which
/// changes no selection.
fn click_while_held(stage: &mut WindowStage, album: &str, modifiers: Modifiers) {
    let at = stage.point_of(album);
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Click a release while core reads a range")
        .allow_draws(2, "GPUI draws the press and the release");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, modifiers, 1);
        hand_on(input, &line);
    });
}

/// Hand on the held answer to the oldest read of `command`, hold the read that follows it, and
/// hand on the selection's answer of `selected`.
fn answer_one(stage: &mut WindowStage, command: &str, selected: &[usize]) {
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = storage_manager_arrow("Move the selection as core answers");
    stage.window.counted(budget, |input| {
        line.release(command);
        assert!(line.hand_on(command), "no read of {command} owes an answer");
        line.hold(command);
        hand_on(input, &line);
        storage.selection_read().owe(Ok(answered(selected)));
    });
}

/// Hand on the answer of `command` that the test held, which nothing waits for any more.
fn answer_late(stage: &mut WindowStage, command: &str) {
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Core answers a read the table dropped");
    stage.window.counted(budget, |input| {
        line.release(command);
        hand_on(input, &line);
    });
}

/// Scroll the rows `count` rows down.
fn scroll_rows(stage: &mut WindowStage, count: u8) {
    let over = stage.point_of("Date added") + gpui::point(gpui::px(0.), gpui::px(100.));
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Scroll the Storage Manager's rows")
        .allow_draws(3, "The scroll and the window core answers for it");
    stage.window.counted(budget, |input| {
        input.visual.simulate_event(ScrollEvent {
            position: over,
            delta: ScrollDelta::Pixels(gpui::point(
                gpui::px(0.),
                -table_row_height() * f32::from(count),
            )),
            ..Default::default()
        });
        hand_on(input, &line);
    });
}

/// A hundred releases, whose first is at `id(0)`.
fn hundred() -> Vec<BridgeStorageRow> {
    (0..100)
        .map(|index| {
            let mut row = rows()[index % 4].clone();
            row.release.id = id(index);
            row
        })
        .collect()
}

/// The releases core was last told are selected.
fn selected(stage: &WindowStage) -> String {
    stage.calls("storage_selection.set_selected").pop().expect("core was told a selection")
}

#[gpui::test]
async fn arrows_move_the_selection(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 3);

    arrow(&mut stage, "down", &[3]);
    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    let inspected = stage.calls("subscribe_storage_inspector.set_request");
    assert_eq!(inspected.last().map(String::as_str), Some(r#""rel-row-3""#));
    stage.point_of("rel-row-3.flac");
    assert_eq!(stage.selected_rows(), [2]);
    arrow(&mut stage, "up", &[2]);
    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    assert_eq!(stage.selected_rows(), [1]);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_after_the_row_scrolls_away_moves_from_it(_cx: &mut TestAppContext) {
    let (mut stage, _listed) = WindowStage::listing(hundred()).await;
    // The list's first row, which the list also builds to measure its rows.
    click(&mut stage, "Album 01", Modifiers::none(), &[0], 2);
    // Five rows exactly, so the sixth is the first in view.
    scroll_rows(&mut stage, 5);

    arrow(&mut stage, "down", &[1]);

    assert_eq!(selected(&stage), format!("[{:?}]", id(1)));
    assert_eq!(stage.selected_rows(), [1]);
    stage.finish();
}

/// The key comes before the window draws the release that arrived above the picked one.
#[gpui::test]
async fn an_arrow_moves_from_the_picked_release_when_a_row_arrives_above_it(
    _cx: &mut TestAppContext,
) {
    let (mut stage, listed) = WindowStage::listing(rows()).await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    let mut arrived = rows();
    arrived.insert(0, row_on_top());

    let down = KeyDownEvent {
        keystroke: Keystroke::parse("down").expect("Down is a keystroke"),
        is_held: false,
        prefer_character_input: false,
    };
    stage.send_before_drawing(&listed, arrived, down.to_platform_input(), &[3]);

    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_after_select_all_moves_from_the_end_of_the_selection(_cx: &mut TestAppContext) {
    let mut releases = hundred();
    releases[99].album.title = "Last album".into();
    let (mut stage, _listed) = WindowStage::listing(releases).await;
    click(&mut stage, "Album 01", Modifiers::none(), &[0], 2);
    keys(&mut stage, "ctrl-a", &(0..100).collect::<Vec<_>>(), 2);

    arrow(&mut stage, "down", &[99]);

    assert_eq!(selected(&stage), format!("[{:?}]", id(99)));
    assert_eq!(stage.selected_rows(), [99]);
    // The arrow scrolls the last release wholly into the table, between its headings and the
    // footer.
    let title = stage.bounds_of("Last album");
    let footer = stage.footer_count(100);
    assert!(title.top() >= stage.bounds_of("Size").bottom(), "{title:?}");
    assert!(title.bottom() <= footer.top(), "{title:?} {footer:?}");
    stage.finish();
}

#[gpui::test]
async fn an_up_arrow_after_select_all_moves_from_the_start_of_the_selection(
    _cx: &mut TestAppContext,
) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 03", Modifiers::none(), &[3], 2);
    keys(&mut stage, "ctrl-a", &[1, 2, 3, 4], 2);

    arrow(&mut stage, "up", &[1]);

    assert_eq!(selected(&stage), r#"["rel-row-1"]"#);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_after_inspect_moves_from_the_inspected_release(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    click(&mut stage, "Album 03", Modifiers { control: true, ..Modifiers::none() }, &[1, 3], 2);
    let at = stage.point_of("Album 01");
    stage.window.input("Open the selection's menu", |input| {
        input.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        input.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    });
    stage.inspecting = true;
    click(&mut stage, "Inspect", Modifiers::none(), &[1], 5);

    arrow(&mut stage, "down", &[2]);

    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_with_the_picked_release_gone_picks_the_first_in_view(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing(rows()).await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    leaves_the_list(&mut stage, &listed, 1);

    arrow(&mut stage, "down", &[1]);

    assert_eq!(selected(&stage), r#"["rel-row-1"]"#);
    stage.finish();
}

/// Give the table the keyboard by Tab, which selects nothing.
fn tab_to_the_table(stage: &mut WindowStage) {
    stage.window.input.activate_accessibility();
    let budget = WorkBudget::discrete("Tab to the table")
        .allow_draws(8, "The focus moves to each control before the table, and to the table");
    stage.window.counted(budget, |input| input.shortcut("tab tab tab tab"));
    assert_eq!(stage.window.input.focused_aria()["role"], "Table");
}

#[gpui::test]
async fn an_arrow_with_no_selection_starts_at_the_first_release_in_sight(_cx: &mut TestAppContext) {
    let (mut stage, _listed) = WindowStage::listing(hundred()).await;
    tab_to_the_table(&mut stage);
    // The release at position 40 is just above the rows in sight.
    scroll_rows(&mut stage, 41);

    arrow(&mut stage, "down", &[41]);

    assert_eq!(selected(&stage), r#"["rel-row-41"]"#);
    assert_eq!(stage.selected_rows(), [41]);
    stage.finish();
}

/// Take the release at `position` out of `listed`, the rows of `stage`'s list.
fn leaves_the_list(stage: &mut WindowStage, listed: &ListedRows, position: usize) {
    listed.lock().unwrap().remove(position);
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("A release leaves the list")
        .allow_draws(3, "The new rows, their count and the top row kept in place");
    stage.window.counted(budget, |input| {
        storage.list_changed();
        hand_on(input, &line);
    });
}

/// A held arrow key moves one release for each read core answers: the presses that arrive while
/// a read runs wait as one.
#[gpui::test]
async fn a_held_arrow_moves_one_release_for_each_answered_read(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down down down");

    answer_one(&mut stage, BESIDE, &[2]);
    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    answer_one(&mut stage, BESIDE, &[3]);

    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    assert_eq!(stage.calls(BESIDE).len(), 2);
    stage.finish();
}

#[gpui::test]
async fn a_held_shift_arrow_extends_one_release_for_each_answered_read(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    stage.window.app.host.line.hold(EXTENSION);
    for _ in 0..3 {
        press_while_held(&mut stage, "shift-down");
    }

    answer_one(&mut stage, EXTENSION, &[1, 2]);
    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2"]"#);
    answer_one(&mut stage, EXTENSION, &[1, 2, 3]);

    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3"]"#);
    assert_eq!(stage.calls(EXTENSION).len(), 2);
    stage.finish();
}

#[gpui::test]
async fn a_click_on_the_selected_release_ends_the_range_on_its_way(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    stage.window.app.host.line.hold(RANGE);
    click_while_held(&mut stage, "Album 03", Modifiers { shift: true, ..Modifiers::none() });
    click_while_held(&mut stage, "Album 01", Modifiers::none());

    answer_late(&mut stage, RANGE);

    assert_eq!(stage.calls(RANGE).len(), 1);
    assert_eq!(selected(&stage), r#"["rel-row-1"]"#);
    assert_eq!(stage.selected_rows(), [0]);
    stage.finish();
}

#[gpui::test]
async fn a_press_of_a_row_drops_the_arrow_that_waits(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down down");

    click(&mut stage, "Album 03", Modifiers::none(), &[3], 2);
    answer_late(&mut stage, BESIDE);

    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    assert_eq!(stage.calls(BESIDE).len(), 1);
    stage.finish();
}

#[gpui::test]
async fn select_all_drops_the_arrow_on_its_way(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down");

    keys(&mut stage, "ctrl-a", &[1, 2, 3, 4], 2);
    answer_late(&mut stage, BESIDE);

    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3", "rel-row-4"]"#);
    stage.finish();
}

#[gpui::test]
async fn a_scroll_drops_the_arrow_on_its_way(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down");

    scroll_rows(&mut stage, 5);
    answer_late(&mut stage, BESIDE);

    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    stage.finish();
}

#[gpui::test]
async fn another_sort_drops_the_arrow_on_its_way(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down");

    click(&mut stage, "Date added", Modifiers::none(), &[2], 3);
    answer_late(&mut stage, BESIDE);

    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    stage.finish();
}

#[gpui::test]
async fn another_sort_keeps_the_inspector_on_its_release_and_file(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;
    stage.window.input.activate_accessibility();
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 3);
    pick_the_file_of_album_two(&mut stage);
    let row = stage.point_of("Album 02");
    let heading = stage.point_of("Artist");
    let selection_reads = stage.calls("subscribe_storage_selection");
    let inspected = stage.calls("subscribe_storage_inspector.set_request");
    let line = stage.window.app.host.line.clone();

    // A sort lists the same releases, so bae asks core nothing about the selection.
    let budget = WorkBudget::discrete("Sort by the artist")
        .allow_draws(4, "The press, the release, the list and its count");
    stage.window.counted(budget, |window| {
        window.visual.simulate_click(heading, Modifiers::none());
        hand_on(window, &line);
    });

    assert_shows_the_picked_file(&mut stage.window.input);
    assert_eq!(stage.calls("subscribe_storage_selection"), selection_reads);
    assert_eq!(stage.calls("subscribe_storage_inspector.set_request"), inspected);
    let budget = WorkBudget::discrete("Open the selected row's menu after a sort")
        .allow_draws(2, "The press and the menu");
    stage.window.counted(budget, |window| WindowStage::right_click(window, row));
    stage.point_of("Move to cloud");
    close_menu(stage);
}

#[gpui::test]
async fn a_search_keeps_the_inspector_on_a_release_it_still_lists(_cx: &mut TestAppContext) {
    let answers: Answers = Arc::new(|request| match request.search.as_str() {
        "2" => rows()[1..2].to_vec(),
        _ => rows(),
    });
    let mut stage = WindowStage::answering(Some(answers)).await;
    show_inspector(&mut stage);
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 3);
    pick_the_file_of_album_two(&mut stage);
    stage.window.input("Put the caret in the Filter field", |input| input.click("storage-search"));

    ask_keeping_the_inspector(&mut stage, "Type a digit", |input| input.type_text("2"));

    assert_eq!(stage.shown_titles(), ["Album 02"]);
    stage.finish();
}

/// A failed read of another filter's list leaves the rows on screen, and bae keeps asking core
/// about them until the list shows the other filter's rows.
#[gpui::test]
async fn a_row_kept_by_a_failed_switch_still_opens_its_release(_cx: &mut TestAppContext) {
    let answers: Answers = Arc::new(|request| match request.filter {
        BridgeStorageFilter::Remote => rows()[1..3].to_vec(),
        _ => rows(),
    });
    let mut stage = WindowStage::answering(Some(answers)).await;
    show_inspector(&mut stage);
    *stage.storage.count_failure.lock().unwrap() =
        Some(BridgeError::diagnostic(BridgeErrorCategory::Internal, "no count".to_owned()));
    stage.ask("Choose the Cloud segment", |input| input.click("cloud"));
    stage.window.input("Close the alert", |input| input.click("alert-answer-0"));
    assert_eq!(stage.errors.take().len(), 1);

    click(&mut stage, "Album 01", Modifiers::none(), &[1], 3);
    stage.point_of("rel-row-1.flac");
    arrow(&mut stage, "down", &[2]);
    stage.point_of("rel-row-2.flac");
    keys(&mut stage, "ctrl-a", &[1, 2, 3, 4], 2);

    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3", "rel-row-4"]"#);
    assert_eq!(stage.calls("subscribe_storage_selection"), [r#"All, """#]);

    // The library changes, the count reads, and the list shows the Cloud rows.
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("The other filter's list reads at last")
        .allow_draws(3, "The list's rows, its count and the selection's answer");
    stage.window.counted(budget, |input| {
        storage.list_changed();
        hand_on(input, &line);
        // The Cloud list has two of the four selected releases.
        let asked = answered(&[1, 2, 3, 4]).asked;
        let held = answered(&[2, 3]).held;
        storage.selection_read().owe(Ok(BridgeStorageSelection { asked, held }));
    });

    assert_eq!(stage.shown_titles(), ["Album 02", "Album 03"]);
    assert_eq!(stage.calls("subscribe_storage_selection"), [r#"All, """#, r#"Remote, """#]);
    stage.finish();
}

/// Click the one file the inspector lists for Album 02 and hand on the file's details.
fn pick_the_file_of_album_two(stage: &mut WindowStage) {
    let click = |input: &mut HarnessWindow| input.click("file:rel-row-2");
    select_file(&mut stage.window, &stage.storage, "Select a file", click, &id(2));
}

/// Send `input`, which asks for another list that has Album 02, the selected release. The
/// inspector keeps that release and its picked file while core owes the selection's answer and
/// once it answers, and opens the release's read no second time.
fn ask_keeping_the_inspector(
    stage: &mut WindowStage,
    label: &'static str,
    input: impl FnOnce(&mut HarnessWindow),
) {
    let line = stage.window.app.host.line.clone();
    let opened = stage.calls("subscribe_storage_inspector.set_request");
    stage.ask_answering(label, &[2], |window| {
        input(window);
        hand_on(window, &line);
        assert_shows_the_picked_file(window);
    });
    assert_shows_the_picked_file(&mut stage.window.input);
    assert_eq!(stage.calls("subscribe_storage_inspector.set_request"), opened);
}

/// The inspector shows a release and a picked file's details.
fn assert_shows_the_picked_file(window: &mut HarnessWindow) {
    let painted = window.painted_words();
    assert!(!painted.iter().any(|words| words == "Select a release"), "{painted:?}");
    assert!(window.visual.debug_bounds("storage-file-close").is_some(), "{painted:?}");
}

/// The press comes before the window draws the release that arrived on top, so it lands on the
/// row the person sees.
#[gpui::test]
async fn a_press_picks_the_release_its_row_drew(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing(rows()).await;
    let at = stage.point_of("Album 02");
    let mut arrived = rows();
    arrived.insert(0, row_on_top());

    let pressed = MouseDownEvent {
        position: at,
        button: MouseButton::Left,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    };
    stage.send_before_drawing(&listed, arrived, pressed.to_platform_input(), &[2]);

    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    stage.finish();
}

/// A release that sorts above the fixture's four.
fn row_on_top() -> BridgeStorageRow {
    let mut row = rows()[0].clone();
    row.release.id = id(9);
    row.album.title = "Album 09".into();
    row
}

mod a_shift_arrow_back_takes_out_the_release_it_leaves {
    use super::*;

    #[gpui::test]
    async fn down_extends(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);

        arrow(&mut stage, "shift-down", &[2, 3]);

        let asked = stage.calls(EXTENSION).pop().expect("core was asked what Shift selects");
        assert!(asked.ends_with(r#"["rel-row-2"], Some("rel-row-2"), 0, false)"#), "{asked}");
        assert_eq!(selected(&stage), r#"["rel-row-2", "rel-row-3"]"#);
        assert_eq!(stage.selected_rows(), [1, 2]);
        stage.finish();
    }

    #[gpui::test]
    async fn up_shrinks(_cx: &mut TestAppContext) {
        let mut stage = WindowStage::open().await;
        click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
        arrow(&mut stage, "shift-down", &[1, 2]);
        arrow(&mut stage, "shift-down", &[1, 2, 3]);

        arrow(&mut stage, "shift-up", &[1, 2]);

        assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2"]"#);
        assert_eq!(stage.selected_rows(), [0, 1]);
        stage.finish();
    }
}

/// Core answers the key once the other filter has cleared the selection, before that filter's
/// rows arrive.
#[gpui::test]
async fn an_arrow_answered_after_another_filter_selects_nothing(_cx: &mut TestAppContext) {
    let answers: Answers = Arc::new(|request| match request.filter {
        BridgeStorageFilter::Remote => rows()[1..3].to_vec(),
        _ => rows(),
    });
    let mut stage = WindowStage::answering(Some(answers)).await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down");
    assert_eq!(stage.calls(BESIDE).len(), 1);

    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Choose the Cloud segment as core answers an arrow key")
        .allow_draws(5, "The press, the release, the list, its count and the selection's answer");
    stage.window.counted(budget, |input| {
        input.click("cloud");
        input.visual.run_until_parked();
        line.release(BESIDE);
        assert!(line.hand_on(BESIDE), "no read of {BESIDE} owes an answer");
        hand_on(input, &line);
        storage.selection_read().owe(Ok(answered(&[])));
    });

    assert_eq!(stage.shown_titles(), ["Album 02", "Album 03"]);
    assert_eq!(selected(&stage), "[]");
    assert_eq!(stage.selected_rows(), [0; 0]);
    stage.finish();
}

/// A Shift press reads the release it picks and the range to it in one read: a release that
/// leaves the list before the read answers is still the range's end.
#[gpui::test]
async fn a_shift_arrow_selects_the_range_its_own_read_answered(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing(rows()).await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    arrow(&mut stage, "shift-down", &[1, 2]);
    stage.window.app.host.line.hold(EXTENSION);
    press_while_held(&mut stage, "shift-down");
    leaves_the_list(&mut stage, &listed, 2);

    answer_one(&mut stage, EXTENSION, &[1, 2, 3]);

    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3"]"#);
    // The list no longer shows the third release, so the range's two other rows show selected.
    assert_eq!(stage.selected_rows(), [0, 1]);
    assert_eq!(stage.calls(EXTENSION).len(), 2);
    assert_eq!(stage.calls(BESIDE), Vec::<String>::new());
    assert_eq!(stage.calls(RANGE), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn a_shift_click_selects_the_range(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);

    click(&mut stage, "Album 03", Modifiers { shift: true, ..Modifiers::none() }, &[1, 3], 2);

    let asked = stage.calls("storage_ids_between");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].ends_with(r#""rel-row-1", "rel-row-3""#), "{asked:?}");
    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-3"]"#);
    assert_eq!(stage.selected_rows(), [0, 2]);
    stage.finish();
}

#[gpui::test]
async fn a_shift_click_after_another_filter_starts_at_its_own_release(_cx: &mut TestAppContext) {
    let answers: Answers = Arc::new(|request| match request.filter {
        BridgeStorageFilter::Remote => rows()[1..3].to_vec(),
        _ => rows(),
    });
    let mut stage = WindowStage::answering(Some(answers)).await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    stage.ask("Choose the Cloud segment with a release selected", |input| input.click("cloud"));

    click(&mut stage, "Album 03", Modifiers { shift: true, ..Modifiers::none() }, &[3], 2);

    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    assert_eq!(stage.selected_rows(), [1]);
    stage.finish();
}

#[gpui::test]
async fn control_a_selects_the_whole_list(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);

    keys(&mut stage, "ctrl-a", &[1, 2, 3, 4], 2);

    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3", "rel-row-4"]"#);
    assert_eq!(stage.selected_rows(), [0, 1, 2, 3]);
    stage.finish();
}

#[gpui::test]
async fn a_window_opens_with_nothing_selected(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::opening(None, None, &[2]).await;

    assert_eq!(selected(&stage), "[]");
    assert_eq!(stage.selected_rows(), [0_usize; 0]);
    stage.finish();
}

/// Press `key` with Album 02 picked: its menu opens under that row, its first line highlighted.
async fn opens_the_picked_rows_menu(key: &str) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    let row = stage.bounds_of("Album 02");

    let budget = WorkBudget::discrete("Open the menu with the keyboard")
        .allow_draws(2, "The press and the menu");
    stage.window.counted(budget, |input| input.shortcut(key));

    assert_menu_under(&mut stage, row);
    stage.point_of("Move to cloud");
    close_menu(stage);
}

/// The open menu is under the row whose title is painted at `row`, its first line highlighted.
fn assert_menu_under(stage: &mut WindowStage, row: Bounds<Pixels>) {
    let tree = stage.window.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes").values();
    let highlighted: Vec<_> = nodes
        .filter(|node| {
            let role = node["aria"]["role"].as_str().unwrap_or_default();
            role.starts_with("MenuItem") && node["aria"]["selected"] == true
        })
        .map(|node| node["aria"]["label"].clone())
        .collect();
    assert_eq!(highlighted, ["Inspect"]);
    // The row below starts a row's height lower, so the menu is at this row.
    let below = stage.bounds_of("Inspect").top() - row.bottom();
    assert!(below > gpui::px(0.) && below < table_row_height(), "{below:?} under {row:?}");
}

fn close_menu(mut stage: WindowStage) {
    stage.window.input("Close the menu", |input| input.shortcut("escape"));
    stage.finish();
}

#[gpui::test]
async fn the_menu_key_opens_the_picked_rows_menu(_cx: &mut TestAppContext) {
    opens_the_picked_rows_menu("menu").await;
}

#[gpui::test]
async fn shift_f10_opens_the_picked_rows_menu(_cx: &mut TestAppContext) {
    opens_the_picked_rows_menu("shift-f10").await;
}

/// Core's answer to where the list shows a release, which the Menu key asks for.
const POSITION: &str = "storage_release_position";

/// Press the Menu key, handing on each of core's answers.
fn menu_key(stage: &mut WindowStage) {
    let budget = storage_manager_menu_key("Open the menu with the keyboard");
    stage.window.counted(budget, |input| input.shortcut("menu"));
}

#[gpui::test]
async fn the_menu_key_scrolls_to_the_picked_row_and_opens_its_menu(_cx: &mut TestAppContext) {
    let (mut stage, _listed) = WindowStage::listing(hundred()).await;
    stage.window.input.activate_accessibility();
    click(&mut stage, "Album 01", Modifiers::none(), &[0], 2);
    let row = stage.bounds_of("Album 01");
    scroll_rows(&mut stage, 5);

    menu_key(&mut stage);

    assert_eq!(stage.selected_rows(), [0]);
    assert_menu_under(&mut stage, row);
    assert_eq!(selected(&stage), format!("[{:?}]", id(0)));
    close_menu(stage);
}

#[gpui::test]
async fn the_menu_key_opens_the_menu_at_the_right_from_right_to_left(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::opening_in("he", None, None, &[]).await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);

    menu_key(&mut stage);

    // The menu starts at the row's leading edge, its right one, past the window's inset around
    // the table and the menu's own inset in the row.
    let face = stage.window.input.visual.debug_bounds("menu-face-0").expect("the menu is open");
    let inset = ThemeSpace::RELATED + ThemeSpace::LINE + ThemeSpace::EDGE;
    assert_eq!(face.right(), GpuiStorageWindow::content_size().width - inset);
    close_menu(stage);
}

#[gpui::test]
async fn the_menu_key_waits_for_the_arrow_before_it(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);
    let row = stage.bounds_of("Album 03");
    stage.window.app.host.line.hold(BESIDE);
    press_while_held(&mut stage, "down");
    press_while_held(&mut stage, "menu");
    assert_eq!(stage.calls(POSITION), [] as [&str; 0]);

    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = storage_manager_menu_key("Open the menu after the arrow's answer");
    stage.window.counted(budget, |input| {
        line.release(BESIDE);
        hand_on(input, &line);
        storage.selection_read().owe(Ok(answered(&[3])));
    });

    assert_menu_under(&mut stage, row);
    let asked = stage.calls(POSITION).pop().expect("core was asked where the release is");
    assert!(asked.ends_with(r#""rel-row-3")"#), "{asked}");
    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    close_menu(stage);
}

#[gpui::test]
async fn the_menu_key_after_select_all_opens_the_menu_of_the_first_row_in_view(
    _cx: &mut TestAppContext,
) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    click(&mut stage, "Album 03", Modifiers::none(), &[3], 2);
    keys(&mut stage, "ctrl-a", &[1, 2, 3, 4], 2);
    let row = stage.bounds_of("Album 01");

    menu_key(&mut stage);

    assert_menu_under(&mut stage, row);
    let asked = stage.calls(BESIDE).pop().expect("core was asked for the first release in view");
    assert!(asked.ends_with("[], 0, false)"), "{asked}");
    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3", "rel-row-4"]"#);
    close_menu(stage);
}

#[gpui::test]
async fn the_menu_key_selects_a_release_that_a_control_click_took_out(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let control = Modifiers { control: true, ..Modifiers::none() };
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    click(&mut stage, "Album 02", control, &[1, 2], 2);
    click(&mut stage, "Album 02", control, &[1], 2);

    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = storage_manager_menu_key("Open the menu of a release outside the selection");
    stage.window.counted(budget, |input| {
        input.shortcut("menu");
        hand_on(input, &line);
        let painted = input.painted_words();
        assert!(painted.iter().any(|words| words == "Inspect"), "{painted:?}");
        assert!(!painted.iter().any(|words| words == "Move to cloud"), "{painted:?}");
        storage.selection_read().owe(Ok(answered(&[2])));
    });

    stage.point_of("Move to cloud");
    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    close_menu(stage);
}

#[gpui::test]
async fn the_menu_key_with_the_picked_release_gone_opens_no_menu(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing(rows()).await;
    let control = Modifiers { control: true, ..Modifiers::none() };
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);
    click(&mut stage, "Album 02", control, &[1, 2], 2);
    leaves_the_list(&mut stage, &listed, 1);

    menu_key(&mut stage);

    let painted = stage.window.input.painted_words();
    assert!(!painted.iter().any(|words| words == "Inspect"), "{painted:?}");
    assert_eq!(stage.calls(POSITION).len(), 1);
    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2"]"#);
    stage.finish();
}
