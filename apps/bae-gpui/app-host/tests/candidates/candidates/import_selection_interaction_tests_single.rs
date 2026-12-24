//! One press or arrow key on a row of the import list.

use bae_gpui_bae_kit::BridgeTriageTab;
use bae_gpui_work_budgets::{import_list_range, import_list_selection};
use gpui::{Modifiers, TestAppContext};

use super::sidebar_stage::{on_tab, skipped_folders, SidebarStage};

/// The Skipped tab with its three broken folders.
async fn skipped() -> SidebarStage {
    let mut stage = SidebarStage::open(skipped_folders()).await;
    stage.click("Skipped");
    assert!(stage.lists("Folder 1"));
    stage
}

fn folders(indices: &[usize]) -> Vec<String> {
    indices.iter().map(|index| format!("/library/folder {index}")).collect()
}

/// The names of the rows of the folders at `indices`.
fn names(indices: &[usize]) -> Vec<String> {
    indices.iter().map(|index| format!("Folder {index}")).collect()
}

#[gpui::test]
async fn clicks_row(_cx: &mut TestAppContext) {
    let mut stage = skipped().await;
    stage.counted(import_list_selection("select a row"), |stage| stage.click("Folder 1"));
    assert_eq!(stage.selected(), folders(&[1]));
    assert_eq!(stage.highlighted(), names(&[1]));
    stage.finish();
}

#[gpui::test]
async fn moves_selection_down(_cx: &mut TestAppContext) {
    let mut stage = skipped().await;
    stage.click("Folder 1");
    stage.counted(import_list_selection("select the next row"), |stage| stage.keys("down"));
    assert_eq!(stage.selected(), folders(&[2]));
    assert_eq!(stage.highlighted(), names(&[2]));
    stage.finish();
}

#[gpui::test]
async fn command_clicks_row(_cx: &mut TestAppContext) {
    let mut stage = skipped().await;
    stage.click("Folder 1");
    stage.counted(import_list_selection("add a row"), |stage| {
        stage.press("Folder 2", Modifiers::control());
    });
    assert_eq!(stage.selected(), folders(&[1, 2]));
    assert_eq!(stage.highlighted(), names(&[1, 2]));
    assert_eq!(stage.calls("keys_between"), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn shift_clicks_row(_cx: &mut TestAppContext) {
    let mut stage = skipped().await;
    stage.click("Folder 1");
    stage.counted(import_list_range("select a range"), |stage| {
        stage.press("Folder 3", Modifiers::shift());
    });
    assert_eq!(stage.selected(), folders(&[1, 2, 3]));
    assert_eq!(stage.highlighted(), names(&[1, 2, 3]));
    let skipped = on_tab(BridgeTriageTab::Skipped);
    let range = (skipped, b"/library/folder 1".to_vec(), b"/library/folder 3".to_vec());
    assert_eq!(stage.calls("keys_between"), [format!("{range:?}")]);
    stage.finish();
}

#[gpui::test]
async fn shift_arrows_down(_cx: &mut TestAppContext) {
    let mut stage = skipped().await;
    stage.click("Folder 1");
    stage.counted(import_list_selection("extend to the next row"), |stage| {
        stage.keys("shift-down");
    });
    assert_eq!(stage.selected(), folders(&[1, 2]));
    assert_eq!(stage.highlighted(), names(&[1, 2]));
    let skipped = on_tab(BridgeTriageTab::Skipped);
    let range = (skipped.clone(), b"/library/folder 1".to_vec(), b"/library/folder 2".to_vec());
    assert_eq!(stage.calls("keys_between"), [format!("{range:?}")]);
    let next = (skipped, vec![b"/library/folder 1".to_vec()], 0_u64, false);
    assert_eq!(stage.calls("release_beside"), [format!("{next:?}")]);
    stage.finish();
}

#[gpui::test]
async fn shift_arrow_twice_extends_by_two(_cx: &mut TestAppContext) {
    let mut stage = skipped().await;
    stage.click("Folder 1");
    stage.keys("shift-down");
    stage.counted(import_list_selection("extend to the row after that"), |stage| {
        stage.keys("shift-down");
    });
    assert_eq!(stage.selected(), folders(&[1, 2, 3]));
    assert_eq!(stage.highlighted(), names(&[1, 2, 3]));
    stage.finish();
}
