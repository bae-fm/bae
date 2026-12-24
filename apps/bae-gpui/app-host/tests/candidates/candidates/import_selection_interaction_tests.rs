//! Select All, and what keeps a selected folder selected.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{BridgeImportListOpening, BridgeImportListViewChange};
use bae_gpui_fake_core::FakeImportListFixtures;
use bae_gpui_work_budgets::{import_list_delivery, import_list_selection};
use gpui::TestAppContext;

use super::{
    sidebar_stage::{
        entries, found_releases, on_tab, page, release_key, releases, selects, SidebarStage,
    },
    table_stage::renders,
};

/// A Found tab of 200 releases, whose first page holds 32, each answered alone and all
/// together.
pub(super) fn two_hundred() -> FakeImportListFixtures {
    let mut fixtures = found_releases();
    let mut first = page(releases(&(1..=32).collect::<Vec<_>>()), (200, 0, 0));
    first.count.rows = 200;
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(first)]);
    fixtures.filters = Some(entries([200, 0, 0, 0, 0, 200]));
    let mut keys: Vec<_> = (1..=200).map(release_key).collect();
    keys.sort();
    fixtures.keys.set(request(), vec![Ok(keys.clone())]);
    selects(&mut fixtures, keys, Vec::new());
    fixtures
}

#[gpui::test]
async fn selects_all(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::beside_the_pane(two_hundred()).await;
    stage.click("Release 1");
    stage.counted(import_list_selection("select all"), |stage| stage.keys("ctrl-a"));
    assert!(stage.lists("200 selected"));
    assert_eq!(stage.calls("keys"), [format!("{:?}", request())]);
    assert_eq!(stage.selected().len(), 200);
    stage.finish();
}

#[gpui::test]
async fn selected_folder_stays_selected_through_its_import(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.click("Release 2");
    stage.list.deliver(&request(), page(releases(&[1, 3]), (2, 1, 0)));
    stage.app.settle().unwrap();
    assert!(!stage.lists("Release 2"));
    assert_eq!(stage.selected(), [String::from_utf8(release_key(2)).unwrap()]);
    stage.finish();
}

#[gpui::test]
async fn a_filter_drops_the_folders_it_hides(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let skipped = on_tab(bae_gpui_bae_kit::BridgeTriageTab::Skipped);
    let hides = BridgeImportListViewChange {
        opening: BridgeImportListOpening::Top,
        left: vec![release_key(2)],
    };
    fixtures.change = Default::default();
    fixtures.change.set((request(), skipped, vec![release_key(2)]), vec![Ok(hides)]);
    selects(&mut fixtures, Vec::new(), Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 2");
    stage.click("Skipped");
    assert_eq!(stage.selected(), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn a_lookup_for_another_folder_renders_no_pane(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::beside_the_pane(found_releases()).await;
    stage.click("Release 1");
    stage.press("Release 2", gpui::Modifiers::control());
    assert!(stage.lists("2 selected"));
    let mut rows = releases(&[1, 2, 3]);
    let bae_gpui_bae_kit::BridgeImportListItem::Candidate { row, .. } = &mut rows[2] else {
        unreachable!("a release is a candidate");
    };
    row.live.identifying = Some(bae_gpui_bae_kit::BridgeIdentifyingStep::Queued);
    let work = stage.counted(import_list_delivery(), |stage| {
        stage.list.deliver(&request(), page(rows, (3, 0, 0)));
    });
    assert_eq!(renders(&work, "GpuiImportBulk"), 0);
    stage.finish();
}
