use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, TestAppContext};

use super::window_stage::WindowStage;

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
        storage.selection_read().owe(Ok(super::window_stage::answered(selected)));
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
    stage.finish();
}

#[gpui::test]
async fn selection_answer_for_rows_no_longer_selected_offers_no_action(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let at = stage.point_of("Album 01");
    WindowStage::press(&mut stage.window.input, at, Modifiers::none(), 1);
    stage.window.input.visual.run_until_parked();
    stage.window.input.visual.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::none());
    stage.window.input.visual.run_until_parked();

    // An answer about another selection.
    stage.answer(&[2]);
    let line = stage.window.app.host.line.clone();
    while line.hand_on_next() {
        stage.window.app.cx.run_until_parked();
    }
    let painted = stage.window.input.painted_words();
    assert!(!painted.iter().any(|words| words == "Move to cloud"), "{painted:?}");

    stage.answer(&[1]);
    while line.hand_on_next() {
        stage.window.app.cx.run_until_parked();
    }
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
        storage.selection_read().owe(Ok(super::window_stage::answered(selected)));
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
    stage.finish();
}

#[gpui::test]
async fn shift_arrow_extends_the_selection(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 02", Modifiers::none(), &[2], 2);

    keys(&mut stage, "shift-down", &[2, 3], 2);

    let asked = stage.calls("storage_ids_between").pop().expect("core was asked for the range");
    assert!(asked.ends_with(r#""rel-row-2", "rel-row-3""#), "{asked}");
    assert_eq!(selected(&stage), r#"["rel-row-2", "rel-row-3"]"#);
    stage.finish();
}

#[gpui::test]
async fn shift_click_selects_the_range_core_answers(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);

    click(&mut stage, "Album 03", Modifiers { shift: true, ..Modifiers::none() }, &[1, 3], 2);

    let asked = stage.calls("storage_ids_between").pop().expect("core was asked for the range");
    assert!(asked.ends_with(r#""rel-row-1", "rel-row-3""#), "{asked}");
    stage.finish();
}

#[gpui::test]
async fn control_a_selects_the_whole_list(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    click(&mut stage, "Album 01", Modifiers::none(), &[1], 2);

    keys(&mut stage, "ctrl-a", &[1, 2, 3, 4], 2);

    assert_eq!(selected(&stage), r#"["rel-row-1", "rel-row-2", "rel-row-3", "rel-row-4"]"#);
    stage.finish();
}
