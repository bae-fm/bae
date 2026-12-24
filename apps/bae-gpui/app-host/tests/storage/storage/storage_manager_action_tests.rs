use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeReleaseStorageAction, BridgeStorageSelection,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, TestAppContext};

use super::window_stage::{answered, id, rows, WindowStage};
use crate::test_strings::english;

/// The window with the menu of `album`, release `index`, open.
async fn menu_of(album: &str, index: usize) -> WindowStage {
    let mut stage = WindowStage::open().await;
    stage.open_menu(album, index, 2);
    stage
}

#[gpui::test]
async fn asks_before_unpinning(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 03", 3).await;

    stage.choose("Ask to unpin", "Unpin", 1);

    stage.window.input.activate_accessibility();
    stage.window.input.accessible_node("AlertDialog", "Unpin Album 03?");
    assert!(stage.calls("unpin_releases").is_empty());
    stage.finish();
}

#[gpui::test]
async fn unpins_release(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 03", 3).await;
    stage.choose("Ask to unpin", "Unpin", 1);

    stage.answer_question("Unpin", "alert-answer-0");

    assert_eq!(stage.calls("unpin_releases"), [r#"["rel-row-3"]"#]);
    stage.finish();
}

/// The window over the fixture's releases and `Album 05`, a second pinned one.
async fn with_two_pinned() -> WindowStage {
    let mut listed = rows();
    let mut second = listed[2].clone();
    second.release.id = id(5);
    second.album.title = "Album 05".into();
    listed.push(second);
    let mut stage = WindowStage::listing(listed).await.0;
    stage.window.input.activate_accessibility();
    stage
}

/// Core's answer to a selection of the pinned releases `releases`.
fn pinned(releases: &[usize]) -> BridgeStorageSelection {
    use BridgeReleaseStorageAction::{MoveToThisDevice, Unpin};
    let mut selection = answered(releases);
    selection.held.as_mut().expect("releases are selected").actions = vec![Unpin, MoveToThisDevice];
    selection
}

/// Click the row of `album` with `modifiers`, and have core answer with `selection`.
fn pick(
    stage: &mut WindowStage,
    album: &str,
    modifiers: Modifiers,
    selection: BridgeStorageSelection,
) {
    let at = stage.point_of(album);
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Click a release")
        .allow_draws(4, "GPUI draws the press, the release and each answer");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, modifiers, 1);
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(selection));
    });
}

/// The names of the lines the open menu offers, from the top.
fn menu_lines(input: &mut HarnessWindow) -> Vec<String> {
    let nodes = input.read_in_order();
    let lines = nodes.iter().filter(|node| {
        node["aria"]["role"].as_str().is_some_and(|role| role.starts_with("MenuItem"))
    });
    lines.map(|node| node["aria"]["label"].as_str().expect("a line has a name").into()).collect()
}

#[gpui::test]
async fn unpins_several_releases(_cx: &mut TestAppContext) {
    let mut stage = with_two_pinned().await;
    pick(&mut stage, "Album 03", Modifiers::none(), pinned(&[3]));
    pick(&mut stage, "Album 05", Modifiers::control(), pinned(&[3, 5]));
    let at = stage.point_of("Album 05");
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Open the selection's menu")
        .allow_draws(4, "GPUI draws the press, the release, the menu and core's answer");
    stage.window.counted(budget, |input| {
        WindowStage::right_click(input, at);
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(pinned(&[3, 5])));
    });

    stage.choose("Ask to unpin several releases", "Unpin", 1);

    stage.window.input.accessible_node("AlertDialog", "Unpin 2 releases?");
    assert!(stage.calls("unpin_releases").is_empty());
    // Core reads the selection again before the releases are unpinned.
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Unpin")
        .allow_draws(4, "GPUI draws the press, the release, the closed question and core's answer");
    stage.window.counted(budget, |input| {
        input.click("alert-answer-0");
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(pinned(&[3, 5])));
    });
    assert_eq!(stage.calls("unpin_releases"), [r#"["rel-row-3", "rel-row-5"]"#]);
    stage.finish();
}

#[gpui::test]
async fn an_early_right_click_keeps_the_selection(_cx: &mut TestAppContext) {
    let mut stage = with_two_pinned().await;
    pick(&mut stage, "Album 03", Modifiers::none(), pinned(&[3]));
    let at = stage.point_of("Album 05");
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Open a menu before core answers")
        .allow_draws(7, "The click, the press, the release, the selection and the menu's lines");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, Modifiers::control(), 1);
        input.visual.run_until_parked();
        WindowStage::right_click(input, at);
        input.visual.run_until_parked();
        assert_eq!(WindowStage::drawn_selected_rows(input), [2, 4]);
        assert_eq!(menu_lines(input), ["Inspect"]);
        input.accessible_node("ProgressIndicator", "Loading");
        storage.selection_read().owe(Ok(pinned(&[3, 5])));
    });

    assert_eq!(stage.selected_rows(), [2, 4]);
    assert!(menu_lines(&mut stage.window.input).iter().any(|line| line == "Unpin"));
    stage.choose("Ask to unpin several releases", "Unpin", 1);
    stage.window.input.accessible_node("AlertDialog", "Unpin 2 releases?");
    stage.finish();
}

#[gpui::test]
async fn asks_before_moving_to_cloud(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 01", 1).await;

    stage.choose("Ask to move to cloud", "Move to cloud", 1);

    stage.answer_question("Cancel", "alert-answer-1");
    assert!(stage.calls("upload_releases").is_empty());
    stage.finish();
}

#[gpui::test]
async fn moves_to_cloud(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 01", 1).await;
    stage.choose("Ask to move to cloud", "Move to cloud", 1);

    stage.answer_question("Move to cloud", "alert-answer-0");

    assert_eq!(stage.calls("upload_releases"), [r#"["rel-row-1"]"#]);
    stage.finish();
}

#[gpui::test]
async fn pins_release(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 02", 2).await;

    stage.choose("Pin", "Pin", 0);

    assert_eq!(stage.calls("queue_pin_releases"), [r#"["rel-row-2"]"#]);
    stage.finish();
}

#[gpui::test]
async fn error_reported_to_this_window_opens_its_alert_here(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    let window = stage.window.window.window_id();
    let alert = stage.alert.clone();
    let error = BridgeError::config("The disk is full".to_owned());
    let error = error.display_error(&english()).expect("a config error shows");

    let budget = WorkBudget::discrete("Report an error");
    stage.window.counted(budget, |input| {
        input.visual.update(|_, cx| {
            alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
        });
    });

    assert!(stage.window.input.alert_message().is_some());
    stage.finish();
}
