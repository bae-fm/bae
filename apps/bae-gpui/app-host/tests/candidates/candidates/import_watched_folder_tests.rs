//! A watched folder's *Refresh*, *Show in file manager* and *Remove folder* in the list's menu.

use bae_gpui_bae_kit::{BridgeFolderScanStatus, BridgeWatchedFolderScanStatus};
use bae_gpui_work_budgets::import_list_reveal_folder;
use gpui::TestAppContext;

use super::{
    sidebar_stage::{answered, found_releases, SidebarStage},
    stage::{folder_scans, watched},
};

fn incoming() -> BridgeWatchedFolderScanStatus {
    watched("Incoming", BridgeFolderScanStatus::NotScanned)
}

fn path() -> Vec<u8> {
    incoming().folder.path
}

/// Have core's watched folders be `folders`.
fn deliver_folders(stage: &mut SidebarStage, folders: Vec<BridgeWatchedFolderScanStatus>) {
    let scans = folder_scans(folders);
    stage.app.cx.update(|cx| {
        stage.store.update(cx, |store, cx| store.apply_folder_scans(scans, cx));
    });
    stage.app.settle().unwrap();
}

/// The list with the watched folder `Incoming`, its menu open over its commands.
async fn folder_menu() -> SidebarStage {
    let mut stage = SidebarStage::open(found_releases()).await;
    deliver_folders(&mut stage, vec![incoming()]);
    stage.open_menu();
    stage.click("Incoming");
    stage
}

#[gpui::test]
async fn refreshes_folder(_cx: &mut TestAppContext) {
    let mut stage = folder_menu().await;
    stage.counted(answered("refresh a folder", 2), |stage| stage.click("Refresh"));
    assert_eq!(stage.calls("refresh_watched_folder"), [format!("{:?}", path())]);
    assert!(stage.lists("Release 1"));
    // The read has ended, so the line takes a press again, which reaches core.
    stage.open_menu();
    stage.click("Incoming");
    stage.click("Refresh");
    let refreshed = format!("{:?}", path());
    assert_eq!(stage.calls("refresh_watched_folder"), [refreshed.clone(), refreshed]);
    stage.finish();
}

#[gpui::test]
async fn show_in_file_manager_reveals_a_watched_folder(_cx: &mut TestAppContext) {
    let mut stage = folder_menu().await;
    let calls = stage.app.host.line.calls().len();
    stage.counted(import_list_reveal_folder(), |stage| stage.click("Show in file manager"));
    let shown = String::from_utf8(path()).expect("the folder's path is text");
    assert_eq!(*stage.asked.borrow(), [format!("reveal {shown}")]);
    assert_eq!(stage.app.host.line.calls().len(), calls);
    // The command closes the menu.
    assert!(!stage.lists("Show in file manager"));
    assert!(!stage.lists("Expand all"));
    stage.finish();
}

#[gpui::test]
async fn removes_folder(_cx: &mut TestAppContext) {
    let mut stage = folder_menu().await;
    stage.counted(answered("remove a folder", 2), |stage| stage.click("Remove folder"));
    assert_eq!(stage.calls("remove_watched_folder"), [format!("{:?}", path())]);
    assert!(stage.lists("Release 1"));
    // The fake changes no folder, so the test delivers the folders core has after the removal.
    deliver_folders(&mut stage, Vec::new());
    stage.open_menu();
    // The menu is open, and it has no line for the folder.
    assert!(stage.lists("Expand all"));
    assert!(!stage.lists("Incoming"));
    stage.finish();
}
