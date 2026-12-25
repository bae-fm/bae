//! Commands of the menus of a broken row and of a group's header.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{BridgeImportListItem, BridgeTriageTab};
use bae_gpui_services::ui_store::MainSection;
use gpui::TestAppContext;

use super::{
    sidebar_stage::{
        answered, broken_folder, folder_key, on_tab, page, release_key, skipped_folders,
        SidebarStage,
    },
    table_stage,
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
    stage.right_click("Combined folder");

    stage.counted(answered("separate a row", 4), |stage| {
        stage.click("Keep as separate releases");
        stage.list.deliver(&skipped, page(vec![broken_folder(2), broken_folder(3)], (0, 0, 2)));
        stage.app.settle().unwrap();
    });

    assert!(!stage.lists("Combined folder"));
    assert!(stage.lists("Folder 2"));
    assert!(stage.lists("Folder 3"));
    assert!(stage.names("Tab").contains(&"Skipped, 2".to_owned()));
    assert_eq!(stage.calls("separate_candidate"), [format!("{:?}", folder_key(1))]);
    stage.finish();
}

#[gpui::test]
async fn combining_goes_on_after_switching(_cx: &mut TestAppContext) {
    let fixtures = table_stage::fixtures(table_stage::grouped(3, &[0]));
    let mut stage = SidebarStage::open(fixtures).await;
    let key = table_stage::group_header(0).group.key;
    stage.importer.combined.lock().unwrap().set(key.clone(), vec![Ok(release_key(1))]);
    stage.ui.update(&mut stage.app.cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
    stage.right_click("Group 0");
    stage.app.host.line.hold("combine_folder");
    stage.counted(answered("combine a folder", 1), |stage| {
        stage.click("Combine as one release");
    });
    assert_eq!(stage.calls("combine_folder"), [format!("{key:?}")]);

    stage.ui.update(&mut stage.app.cx, |ui, cx| ui.navigate_to_library_root(cx));
    stage.leave();
    stage.app.host.line.release("combine_folder");
    assert!(stage.app.host.line.hand_on("combine_folder"), "leaving Import ended the combine");
    stage.app.settle().unwrap();

    let section = stage.ui.read_with(&stage.app.cx, |ui, _| ui.active_section());
    assert_eq!(section, MainSection::Library);
    stage.finish();
}
