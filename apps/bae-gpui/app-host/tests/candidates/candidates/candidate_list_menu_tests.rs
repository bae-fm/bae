//! The candidate list's menu: what it lists, what each line asks, and what an open menu takes up
//! as the list changes.

use bae_gpui_bae_kit::{BridgeFolderScanStatus, BridgeImportListOrder, BridgePendingFilter};
use bae_gpui_import_window::{CandidateListMenuState, ImportListControls};
use bae_gpui_work_budgets::{import_folder_lines, WorkBudget};
use gpui::TestAppContext;

use super::stage::{complete, controls, entries, menu_state, watched, with_menu, Stage};
use crate::component_window::takes_clicks;

async fn opened(menu: CandidateListMenuState) -> Stage<ImportListControls> {
    let mut stage = controls(with_menu(menu)).await;
    stage.press(WorkBudget::discrete("open the list's menu"), "import-list-menu");
    stage
}

fn show(stage: &mut Stage<ImportListControls>, label: &'static str, menu: CandidateListMenuState) {
    stage.change(label, |controls, window, cx| controls.show(with_menu(menu), window, cx));
}

/// The words under the heading `heading`, `count` of them.
fn under(stage: &mut Stage<ImportListControls>, heading: &str, count: usize) -> Vec<String> {
    let words = stage.words();
    let at = words.iter().position(|word| word == heading).expect("the menu has the heading");
    words[at + 1..at + 1 + count].to_vec()
}

#[gpui::test]
async fn folders_section_shows_reading_until_core_sends_the_folders(_cx: &mut TestAppContext) {
    let mut menu = menu_state(Vec::new(), complete());
    menu.folders = None;
    let mut stage = opened(menu).await;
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
async fn entries_arriving_fill_the_filter_section(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(Vec::new(), complete())).await;

    show(&mut stage, "entries arrive", menu_state(entries(0), complete()));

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
async fn a_folder_that_arrives_shows_in_an_open_menu(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;

    let mut menu = menu_state(entries(0), complete());
    menu.folders.as_mut().unwrap().push(watched("Downloads", complete()));
    show(&mut stage, "a folder arrives", menu);

    assert_eq!(under(&mut stage, "Folders", 3), ["Add a folder…", "Imports", "Downloads"]);
    stage.close();
}

#[gpui::test]
async fn an_open_folder_stays_open_as_the_counts_move(_cx: &mut TestAppContext) {
    let mut stage = opened(menu_state(entries(0), complete())).await;
    stage.press_named(import_folder_lines("open a folder's lines"), "Imports");

    let mut menu = menu_state(entries(1), complete());
    menu.folders.as_mut().unwrap().insert(0, watched("Downloads", complete()));
    show(&mut stage, "the list changes", menu);

    stage.press_named(WorkBudget::discrete("remove the folder"), "Remove folder");
    assert_eq!(stage.log(), [format!("remove {:?}", b"/Imports")]);
    stage.close();
}

/// The lines of the folder Imports, opened.
async fn folder_opened(menu: CandidateListMenuState) -> Stage<ImportListControls> {
    let mut stage = opened(menu).await;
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
    let mut menu = menu_state(entries(0), complete());
    menu.refreshing_folders.insert(menu.folders.as_ref().unwrap()[0].folder.path.clone());
    let mut stage = folder_opened(menu).await;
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
    let mut menu = menu_state(entries(0), complete());
    menu.has_groups = true;
    show(&mut stage, "groups arrive", menu);
    stage.press_named(WorkBudget::discrete("collapse every group"), "Collapse all");
    assert_eq!(stage.log(), ["groups false"]);
    stage.close();
}

#[gpui::test]
async fn expand_all_opens_every_group(_cx: &mut TestAppContext) {
    let mut menu = menu_state(entries(0), complete());
    menu.has_groups = true;
    let mut stage = opened(menu).await;
    stage.press_named(WorkBudget::discrete("open every group"), "Expand all");
    assert_eq!(stage.log(), ["groups true"]);
    stage.close();
}

#[gpui::test]
async fn a_filter_that_hides_rows_marks_the_button(_cx: &mut TestAppContext) {
    let mut menu = menu_state(entries(1), complete());
    let mut stage = controls(with_menu(menu.clone())).await;
    let dot = |stage: &mut Stage<ImportListControls>| {
        stage.layers.component.input.visual.debug_bounds("import-list-filter-dot")
    };
    assert_eq!(dot(&mut stage), None);
    menu.pending_filter = BridgePendingFilter::InProgress;
    show(&mut stage, "a filter narrows the list", menu);
    assert!(dot(&mut stage).is_some());
    stage.close();
}
