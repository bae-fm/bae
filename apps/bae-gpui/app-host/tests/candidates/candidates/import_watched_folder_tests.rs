//! A watched folder's *Refresh* and *Remove folder* in the list's menu.

use bae_gpui_bae_kit::{BridgeFolderScanStatus, BridgeWatchedFolderScanStatus};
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
        stage.store.update(cx, |store, cx| store.apply_folder_scans(scans, cx)).unwrap();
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
