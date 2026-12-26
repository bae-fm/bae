//! The actions of the pane for several folders on the Found tab's selection.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeCandidateActionGroup, BridgeSelectionOffer};
use gpui::TestAppContext;

use super::sidebar_stage::{
    answered, found_releases, page, release_key, releases, selects, summary, SidebarStage,
};

fn offers(action: BridgeCandidateAction) -> Vec<BridgeSelectionOffer> {
    let group = BridgeCandidateActionGroup::Importing;
    [action, BridgeCandidateAction::RevealFolder]
        .map(|action| BridgeSelectionOffer { action, count: 2, enabled: true, group })
        .to_vec()
}

/// Select both of Found's rows, press the control of `action`, and have core answer `tabs` with
/// `rows` and a selection that offers `offered`.
async fn runs(
    action: BridgeCandidateAction,
    control: &str,
    rows: &[usize],
    tabs: (u32, u32, u32),
    offered: BridgeCandidateAction,
) -> SidebarStage {
    let mut fixtures = found_releases();
    let keys = vec![release_key(1), release_key(2)];
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(page(releases(&[1, 2]), (2, 0, 0)))]);
    fixtures.keys.set(request(), vec![Ok(keys.clone())]);
    selects(&mut fixtures, keys.clone(), offers(action));
    fixtures.action.set((request(), action, keys.clone()), vec![Ok(Vec::new())]);
    let mut stage = SidebarStage::beside_the_pane(fixtures).await;
    stage.click("Release 1");
    stage.keys("ctrl-a");
    stage.counted(answered("run on the selection", 3), |stage| stage.click_named(control));
    stage.list.deliver(&request(), page(releases(rows), tabs));
    stage.list.deliver_selection(summary(2, offers(offered)));
    stage.app.settle().unwrap();
    let call = (request(), action, keys);
    assert_eq!(stage.calls("run_selection_action"), [format!("{call:?}")]);
    assert_eq!(stage.calls("selection_action_progress"), [""]);
    stage
}

#[gpui::test]
async fn skips_selection(_cx: &mut TestAppContext) {
    let (skip, restore) = (BridgeCandidateAction::Skip, BridgeCandidateAction::Restore);
    let mut stage = runs(skip, "Skip selected 2", &[], (0, 0, 2), restore).await;
    assert!(stage.lists("Nothing here yet"));
    let tabs = stage.names("Tab");
    assert!(tabs.contains(&"Found, 0".to_owned()) && tabs.contains(&"Skipped, 2".to_owned()));
    assert!(stage.lists("Restore to pending"));
    assert!(stage.names("Button").contains(&"Restore to pending 2".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn identifies_selection(_cx: &mut TestAppContext) {
    let identify = BridgeCandidateAction::Identify;
    let stop = BridgeCandidateAction::CancelIdentification;
    let mut stage = runs(identify, "Identify selected 2", &[1, 2], (2, 0, 0), stop).await;
    assert!(stage.lists("Stop identifying selected"));
    assert!(stage.names("Button").contains(&"Stop identifying selected 2".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn imports_selection(_cx: &mut TestAppContext) {
    let import = BridgeCandidateAction::Import;
    let cancel = BridgeCandidateAction::CancelImport;
    let mut stage = runs(import, "Import 2", &[1, 2], (2, 0, 0), cancel).await;
    assert!(stage.lists("Cancel import of selected"));
    assert!(stage.names("Button").contains(&"Cancel import of selected 2".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn a_third_press_replaces_the_second(_cx: &mut TestAppContext) {
    const FOLDERS: &str = "selection_source_folders";
    let mut fixtures = found_releases();
    let keys = vec![release_key(1), release_key(2)];
    fixtures.keys.set(request(), vec![Ok(keys.clone())]);
    selects(&mut fixtures, keys.clone(), offers(BridgeCandidateAction::Skip));
    let folders = vec![b"/music/Release 1".to_vec(), b"/music/Release 2".to_vec()];
    fixtures.folders.set((request(), keys.clone()), vec![Ok(folders)]);
    let mut stage = SidebarStage::beside_the_pane(fixtures).await;
    stage.click("Release 1");
    stage.keys("ctrl-a");
    stage.app.host.line.hold(FOLDERS);
    stage.click_control("bulk-reveal-folder");
    stage.click_control("bulk-reveal-folder");

    stage.counted(answered("show the selection's folders a third time", 0), |stage| {
        stage.click_control("bulk-reveal-folder")
    });

    let call = format!("{:?}", (request(), keys));
    assert_eq!(stage.calls(FOLDERS), [call.clone(), call.clone(), call]);
    let waiting = stage.app.host.line.snapshot().pending_calls;
    assert_eq!(waiting.iter().filter(|call| call.name == FOLDERS).count(), 1, "{waiting:?}");

    stage.ui.update(&mut stage.app.cx, |ui, cx| ui.navigate_to_library_root(cx));
    stage.leave();
    stage.app.host.line.release(FOLDERS);

    assert!(!stage.app.host.line.hand_on(FOLDERS), "leaving Import left a showing waiting");
    stage.app.settle().unwrap();
    assert_eq!(*stage.asked.borrow(), Vec::<String>::new());
    stage.finish();
}
