//! A watched folder's *Refresh* and *Remove folder* in the list's menu.

use bae_gpui_bae_kit::{
    path_bytes, BridgeFolderScanStatus, BridgeFolderScans, BridgeWatchedFolder,
    BridgeWatchedFolderScanStatus,
};
use gpui::TestAppContext;

use super::sidebar_stage::{answered, found_releases, SidebarStage};

fn path() -> Vec<u8> {
    path_bytes(std::path::Path::new("/incoming"))
}

/// The list with the watched folder `Incoming`, its menu open over its commands.
async fn folder_menu() -> SidebarStage {
    let mut stage = SidebarStage::open(found_releases()).await;
    let folder = BridgeWatchedFolder {
        path: path(),
        path_text: "/incoming".into(),
        name: "Incoming".into(),
    };
    let status = BridgeFolderScanStatus::NotScanned;
    let scans = BridgeFolderScans {
        statuses: vec![BridgeWatchedFolderScanStatus { folder, status }],
        scanning: false,
        has_problem: false,
        alerts: Vec::new(),
    };
    stage.app.cx.update(|cx| {
        stage.store.update(cx, |store, cx| store.apply_folder_scans(scans, cx)).unwrap();
    });
    stage.app.settle().unwrap();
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
    // The read has ended, so the line is on again.
    let refreshing =
        stage.ui.read_with(&stage.app.cx, |ui, _| ui.is_watched_folder_refreshing(&path()));
    assert!(!refreshing);
    stage.finish();
}

#[gpui::test]
async fn removes_folder(_cx: &mut TestAppContext) {
    let mut stage = folder_menu().await;
    stage.counted(answered("remove a folder", 2), |stage| stage.click("Remove folder"));
    assert_eq!(stage.calls("remove_watched_folder"), [format!("{:?}", path())]);
    assert!(stage.lists("Release 1"));
    stage.finish();
}
