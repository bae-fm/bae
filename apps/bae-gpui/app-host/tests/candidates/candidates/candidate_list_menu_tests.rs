//! The candidate list's menu: what it lists, what each line asks, and what an open menu takes up
//! as the list changes.

use bae_gpui_bae_kit::{BridgeFolderScanStatus, BridgeImportListOrder, BridgePendingFilter};
use bae_gpui_import_window::{ImportListControls, ImportListControlsState};
use bae_gpui_work_budgets::{import_folder_lines, WorkBudget};
use gpui::TestAppContext;

use super::stage::{complete, controls, entries, folders, menu, menu_state, watched, Stage};
use crate::component_window::takes_clicks;

async fn opened(state: ImportListControlsState) -> Stage<ImportListControls> {
    let mut stage = controls(state).await;
    stage.press(WorkBudget::discrete("open the list's menu"), "import-list-menu");
    stage
}

fn show(
    stage: &mut Stage<ImportListControls>,
    label: &'static str,
    state: ImportListControlsState,
) {
    stage.change(label, |controls, window, cx| controls.show(state, window, cx));
}

/// The words under the heading `heading`, `count` of them.
fn under(stage: &mut Stage<ImportListControls>, heading: &str, count: usize) -> Vec<String> {
    let words = stage.words();
    let at = words.iter().position(|word| word == heading).expect("the menu has the heading");
    words[at + 1..at + 1 + count].to_vec()
}

#[gpui::test]
async fn folders_section_shows_reading_until_core_sends_the_folders(_cx: &mut TestAppContext) {
    let mut state = menu_state(Vec::new(), complete());
    state.folder_scans = None;
    let mut stage = opened(state).await;
    assert_eq!(under(&mut stage, "Folders", 2), ["Add a folder…", "Reading…"]);
    assert!(!stage.words().contains(&"Imports".to_owned()));
    let reading = stage.node("MenuItemRadio", "Reading…");
    assert!(!takes_clicks(&reading), "{reading}");
    stage.close();
}

#[gpui::test]
async fn the_counts_move_in_the_menu(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    let idle = stage.node("MenuItemRadio", "In progress (0)");
    assert!(!takes_clicks(&idle), "{idle}");

    show(&mut stage, "counts move", menu_state(entries(1), complete()));

    let running = stage.node("MenuItemRadio", "In progress (1)");
    assert!(takes_clicks(&running), "{running}");
    assert!(stage.words().contains(&"Not looked up (2)".to_owned()));
    stage.close();
}

#[gpui::test]
async fn filter_section_shows_reading_until_core_sends_the_entries(_cx: &mut TestAppContext) {
    let mut state = menu_state(Vec::new(), complete());
    menu(&mut state).pending_filter_entries = None;
    let mut stage = opened(state).await;
    assert_eq!(under(&mut stage, "Filter", 1), ["Reading…"]);
    let reading = stage.node("MenuItemRadio", "Reading…");
    assert!(!takes_clicks(&reading), "{reading}");

    show(&mut stage, "entries arrive", menu_state(entries(0), complete()));

    assert!(!stage.words().contains(&"Reading…".to_owned()));
    assert_eq!(under(&mut stage, "Filter", 3), ["All (3)", "In progress (0)", "Not looked up (3)"]);
    stage.close();
}

#[gpui::test]
async fn a_scan_state_reaches_the_folders_line(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    let line = stage.node("MenuItem", "Imports");
    assert!(line["aria"]["description"].is_null(), "{line}");

    let failed = BridgeFolderScanStatus::Failed {
        error: "The volume could not be reached.".into(),
        on_network_volume: false,
    };
    show(&mut stage, "a scan fails", menu_state(entries(0), failed));

    let line = stage.node("MenuItem", "Imports");
    assert_eq!(line["aria"]["description"], "The volume could not be reached.");
    stage.close();
}

#[gpui::test]
async fn a_scanning_folders_line_says_so(_cx: &mut TestAppContext) {
    let scanning = BridgeFolderScanStatus::Scanning { on_network_volume: false };
    let mut stage = opened(menu_state(entries(0), scanning)).await;
    let line = stage.node("MenuItem", "Imports");
    assert_eq!(line["aria"]["description"], "Scanning folders");
    stage.close();
}

#[gpui::test]
async fn a_scanning_network_folders_line_says_both(_cx: &mut TestAppContext) {
    let scanning = BridgeFolderScanStatus::Scanning { on_network_volume: true };
    let mut stage = opened(menu_state(entries(0), scanning)).await;
    let line = stage.node("MenuItem", "Imports");
    assert_eq!(
        line["aria"]["description"],
        "Scanning folders\nNetwork folder. Changes made on other computers are checked every 15 minutes."
    );
    stage.close();
}

#[gpui::test]
async fn a_folder_that_arrives_shows_in_an_open_menu(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;

    let mut state = menu_state(entries(0), complete());
    folders(&mut state).push(watched("Downloads", complete()));
    show(&mut stage, "a folder arrives", state);

    assert_eq!(under(&mut stage, "Folders", 3), ["Add a folder…", "Imports", "Downloads"]);
    stage.close();
}

#[gpui::test]
async fn an_open_folder_stays_open_as_the_counts_move(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    stage.press_named(import_folder_lines("open a folder's lines"), "Imports");

    let mut state = menu_state(entries(1), complete());
    folders(&mut state).insert(0, watched("Downloads", complete()));
    show(&mut stage, "the list changes", state);

    stage.press_named(WorkBudget::discrete("remove the folder"), "Remove folder");
    assert_eq!(stage.log(), [format!("remove {:?}", b"/Imports")]);
    stage.close();
}

/// The lines of the folder Imports, opened.
async fn folder_opened(state: ImportListControlsState) -> Stage<ImportListControls> {
    let mut stage = opened(state).await;
    stage.press_named(import_folder_lines("open a folder's lines"), "Imports");
    stage
}

#[gpui::test]
async fn refresh_reads_the_folder_again(_cx: &mut TestAppContext) {
    let mut stage = folder_opened(menu_state(entries(0), complete())).await;
    stage.press_named(WorkBudget::discrete("refresh a folder"), "Refresh");
    assert_eq!(stage.log(), ["refresh Imports"]);
    stage.close();
}

#[gpui::test]
async fn a_folder_being_refreshed_cannot_be_refreshed_again(_cx: &mut TestAppContext) {
    let mut state = menu_state(entries(0), complete());
    let path = folders(&mut state)[0].folder.path.clone();
    menu(&mut state).refreshing_folders.insert(path);
    let mut stage = folder_opened(state).await;
    let line = stage.node("MenuItemRadio", "Refreshing…");
    assert!(!takes_clicks(&line), "{line}");
    stage.close();
}

#[gpui::test]
async fn show_in_file_manager_reveals_the_folder(_cx: &mut TestAppContext) {
    let mut stage = folder_opened(menu_state(entries(0), complete())).await;
    stage.press_named(WorkBudget::discrete("reveal a folder"), "Show in file manager");
    assert_eq!(stage.log(), [format!("reveal {:?}", b"/Imports")]);
    stage.close();
}

#[gpui::test]
async fn remove_folder_stops_watching_it(_cx: &mut TestAppContext) {
    let mut stage = folder_opened(menu_state(entries(0), complete())).await;
    stage.press_named(WorkBudget::discrete("remove a folder"), "Remove folder");
    assert_eq!(stage.log(), [format!("remove {:?}", b"/Imports")]);
    stage.close();
}

#[gpui::test]
async fn an_order_is_chosen(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    assert_eq!(stage.node("MenuItemRadio", "Newest first")["aria"]["toggled"], "True");
    stage.press_named(WorkBudget::discrete("choose an order"), "Oldest first");
    assert_eq!(stage.log(), [format!("sort {:?}", BridgeImportListOrder::OldestFirst)]);
    stage.close();
}

#[gpui::test]
async fn add_a_folder_asks_for_one(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    stage.press_named(WorkBudget::discrete("add a folder"), "Add a folder…");
    assert_eq!(stage.log(), ["add folder ()"]);
    stage.close();
}

#[gpui::test]
async fn expand_all_and_collapse_all_need_groups(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    for line in ["Expand all", "Collapse all"] {
        let node = stage.node("MenuItemRadio", line);
        assert!(!takes_clicks(&node), "{node}");
    }
    let mut state = menu_state(entries(0), complete());
    menu(&mut state).has_groups = true;
    show(&mut stage, "groups arrive", state);
    stage.press_named(WorkBudget::discrete("collapse every group"), "Collapse all");
    assert_eq!(stage.log(), ["groups false"]);
    stage.close();
}

#[gpui::test]
async fn expand_all_opens_every_group(_cx: &mut TestAppContext) {
    let mut state = menu_state(entries(0), complete());
    menu(&mut state).has_groups = true;
    let mut stage = opened(state).await;
    stage.press_named(WorkBudget::discrete("open every group"), "Expand all");
    assert_eq!(stage.log(), ["groups true"]);
    stage.close();
}

#[gpui::test]
async fn a_filter_that_hides_rows_marks_the_button(_cx: &mut TestAppContext) {
    let mut state = menu_state(entries(1), complete());
    let mut stage = controls(state.clone()).await;
    let dot = |stage: &mut Stage<ImportListControls>| {
        stage.layers.component.input.visual.debug_bounds("import-list-filter-dot")
    };
    assert_eq!(dot(&mut stage), None);
    menu(&mut state).pending_filter = BridgePendingFilter::InProgress;
    show(&mut stage, "a filter narrows the list", state);
    assert!(dot(&mut stage).is_some());
    stage.close();
}

#[gpui::test]
async fn the_highlight_stays_on_its_line_as_a_folder_arrives(_cx: &mut TestAppContext) {
    let mut state = menu_state(entries(0), complete());
    menu(&mut state).has_groups = true;
    let mut stage = opened(state.clone()).await;
    // Up from no highlight goes to the last line, Collapse all.
    stage.keys("up");

    folders(&mut state).insert(0, watched("Archive", complete()));
    show(&mut stage, "a folder arrives", state);
    stage.keys("enter");

    assert_eq!(stage.log(), ["groups false"]);
    stage.close();
}
