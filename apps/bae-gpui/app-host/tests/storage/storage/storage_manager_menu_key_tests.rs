use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_storage_manager::{table_row_height, GpuiStorageWindow};
use bae_gpui_work_budgets::{storage_manager_menu_key, WorkBudget};
use gpui::{Bounds, Modifiers, Pixels, TestAppContext};

use super::{
    storage_manager_selection_tests::{
        click, close_menu, hundred, keys, leaves_the_list, press_while_held, scroll_rows, selected,
        BESIDE,
    },
    window_stage::{answered, hand_on, id, rows, WindowStage},
};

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
