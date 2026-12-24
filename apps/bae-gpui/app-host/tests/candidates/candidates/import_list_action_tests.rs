//! A command of a broken row's menu.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{BridgeImportListItem, BridgeTriageTab};
use gpui::{Modifiers, MouseButton, TestAppContext};

use super::sidebar_stage::{
    answered, broken_folder, folder_key, on_tab, page, skipped_folders, SidebarStage,
};

#[gpui::test]
async fn separates_broken_row(_cx: &mut TestAppContext) {
    let mut fixtures = skipped_folders();
    let skipped = on_tab(BridgeTriageTab::Skipped);
    let mut combined = broken_folder(1);
    let BridgeImportListItem::Invalid { invalid_candidate, .. } = &mut combined else {
        unreachable!("a broken folder is invalid");
    };
    invalid_candidate.separable = true;
    invalid_candidate.source_folder_name = "Combined folder".into();
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(page(Vec::new(), (0, 0, 1)))]);
    fixtures.pages.set(skipped.clone(), vec![Ok(page(vec![combined], (0, 0, 1)))]);
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Skipped");
    let painted = stage.window.painted_texts();
    let row = painted.iter().find(|(words, _)| words == "Combined folder").expect("the row");
    let at = row.1.center();
    stage.window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    stage.window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    stage.app.settle().unwrap();

    stage.counted(answered("separate a row", 2), |stage| {
        stage.click("Keep as separate releases");
    });
    stage.list.deliver(&skipped, page(vec![broken_folder(2), broken_folder(3)], (0, 0, 2)));
    stage.app.settle().unwrap();

    assert!(!stage.lists("Combined folder"));
    assert!(stage.lists("Folder 2"));
    assert!(stage.lists("Folder 3"));
    assert!(stage.names("Tab").contains(&"Skipped, 2".to_owned()));
    assert_eq!(stage.calls("separate_candidate"), [format!("{:?}", folder_key(1))]);
    stage.finish();
}
