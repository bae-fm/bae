use std::sync::Arc;

use bae_gpui_bae_kit::BridgeStorageRow;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    InputEvent, Modifiers, MouseButton, MouseDownEvent, ScrollDelta, ScrollEvent, TestAppContext,
};

use super::window_stage::{answered, id, rows, WindowStage};

/// Click the row of `album` with `modifiers`, handing on the selection's answer of
/// `selected`, within a budget of `answers` separate visible answers.
fn click(
    stage: &mut WindowStage,
    album: &str,
    modifiers: Modifiers,
    selected: &[usize],
    answers: usize,
) {
    let at = stage.point_of(album);
    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let inspecting = stage.inspecting;
    let budget = WorkBudget::discrete("Click a release")
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, modifiers, 1);
        input.visual.run_until_parked();
        // A click with Shift asks core for the range before it selects.
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
        storage.selection_read().owe(Ok(answered(selected)));
        // The inspector asks about a sole release once the selection's answer names it.
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
        if let (true, [release]) = (inspecting, selected) {
            WindowStage::owe_inspector(&storage, *release);
        }
    });
}

/// The window with its inspector open.
async fn inspecting() -> WindowStage {
    let mut stage = WindowStage::open().await;
    stage.window.input("Show the inspector", |input| input.click("storage-inspector"));
    stage.inspecting = true;
    stage
}

#[gpui::test]
async fn clicks_release(_cx: &mut TestAppContext) {
    let mut stage = inspecting().await;

    click(&mut stage, "Album 02", Modifiers::none(), &[2], 3);

    let selected = stage.calls("storage_selection.set_selected");
    assert_eq!(selected.last().map(String::as_str), Some(r#"["rel-row-2"]"#));
    let inspected = stage.calls("subscribe_storage_inspector.set_request");
    assert_eq!(inspected.last().map(String::as_str), Some(r#""rel-row-2""#));
    stage.point_of("No files");
    assert_eq!(stage.selected_rows(), [1]);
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
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
        let painted = input.painted_words();
        assert!(!painted.iter().any(|words| words == "Move to cloud"), "{painted:?}");
        storage.selection_read().owe(Ok(answered(&[1])));
        // The fake waits for no first answer after the stale one, so the test hands this on.
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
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
        input.visual.run_until_parked();
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
        storage.selection_read().owe(Ok(answered(selected)));
    });
}

/// The releases core was last told are selected.
fn selected(stage: &WindowStage) -> String {
    stage.calls("storage_selection.set_selected").pop().expect("core was told a selection")
}

#[gpui::test]
async fn arrows_move_the_selection(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);

    keys(&mut stage, "down", &[3], 1);
    assert_eq!(selected(&stage), r#"["rel-row-3"]"#);
    keys(&mut stage, "up", &[2], 1);
    assert_eq!(selected(&stage), r#"["rel-row-2"]"#);
    assert_eq!(stage.selected_rows(), [1]);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_picks_the_first_row_in_view_when_the_picked_one_is_not(_cx: &mut TestAppContext) {
    let many = |_: &_| {
        (0..100)
            .map(|index| {
                let mut row = rows()[index % 4].clone();
                row.release.id = id(index);
                row
            })
            .collect()
    };
    let mut stage = WindowStage::answering(Some(Arc::new(many))).await;
    // The list's first row, which the list also builds to measure its rows.
    click(&mut stage, "Album 01", Modifiers::none(), &[0], 2);
    let over = stage.point_of("Date added") + gpui::point(gpui::px(0.), gpui::px(100.));

    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("Scroll the picked row away and press an arrow key")
        .allow_draws(5, "The scroll, the press, its selection, the answer and the new window");
    stage.window.counted(budget, |input| {
        // Five rows exactly, so the sixth is the first in view.
        input.visual.simulate_event(ScrollEvent {
            position: over,
            delta: ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-140.))),
            ..Default::default()
        });
        input.visual.run_until_parked();
        // Core hasn't answered the scrolled window yet, so the first row is still loaded, as
        // it is while it is inside the margin core keeps around the rows on screen.
        input.shortcut("down");
        input.visual.run_until_parked();
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
        storage.selection_read().owe(Ok(answered(&[5])));
    });

    assert_eq!(selected(&stage), format!("[{:?}]", id(5)));
    assert_eq!(stage.selected_rows(), [5]);
    stage.finish();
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

#[gpui::test]
async fn shift_arrow_extends_the_selection(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);

    keys(&mut stage, "shift-down", &[2, 3], 2);

    let asked = stage.calls("storage_ids_between").pop().expect("core was asked for the range");
    assert!(asked.ends_with(r#""rel-row-2", "rel-row-3""#), "{asked}");
    assert_eq!(selected(&stage), r#"["rel-row-2", "rel-row-3"]"#);
    assert_eq!(stage.selected_rows(), [1, 2]);
    stage.finish();
}

#[gpui::test]
async fn shift_click_selects_the_range_core_answers(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);

    click(&mut stage, "Album 03", Modifiers { shift: true, ..Modifiers::none() }, &[1, 3], 2);

    let asked = stage.calls("storage_ids_between").pop().expect("core was asked for the range");
    assert!(asked.ends_with(r#""rel-row-1", "rel-row-3""#), "{asked}");
    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-3"]"#);
    assert_eq!(stage.selected_rows(), [0, 2]);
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
    // The row below starts a row's height lower, so the menu is at the picked row.
    let below = stage.bounds_of("Inspect").top() - row.bottom();
    assert!(below > gpui::px(0.) && below < gpui::px(28.), "{below:?} under {row:?}");
    stage.point_of("Move to cloud");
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
