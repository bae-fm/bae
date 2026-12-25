//! Found's filter in the list's menu.

use bae_gpui_app_host::{component_window::takes_clicks, import_fixtures::request};
use bae_gpui_bae_kit::{BridgeNarrowedCount, BridgePendingFilter};
use bae_gpui_work_budgets::{import_list_press, import_list_view_change};
use gpui::TestAppContext;

use super::sidebar_stage::{changes, found_releases, page, releases, SidebarStage};

/// Whether the menu line `name` can be chosen.
fn choosable(stage: &mut SidebarStage, name: &str) -> bool {
    stage.window.activate_accessibility();
    stage.redraw();
    let nodes = stage.window.read_in_order();
    let line = nodes.iter().find(|node| node["aria"]["label"] == name);
    takes_clicks(line.unwrap_or_else(|| panic!("the menu has no line {name}")))
}

#[gpui::test]
async fn menu_shows_found_counts(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.counted(import_list_press("open the list's menu"), SidebarStage::open_menu);
    for title in ["All (3)", "Needs you (1)", "Not looked up (2)"] {
        assert!(choosable(&mut stage, title), "{title}");
    }
    for title in ["In progress (0)", "Identified (0)", "Unmatched (0)"] {
        assert!(!choosable(&mut stage, title), "{title}");
    }
    assert_eq!(stage.calls("subscribe_filter_entries"), [""]);
    assert_eq!(stage.calls("view_change"), Vec::<String>::new());
    stage.keys("escape");
    stage.finish();
}

#[gpui::test]
async fn filter_narrows_found_rows(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let mut filtered = request();
    filtered.view.pending_filter = BridgePendingFilter::NeedsYou;
    let mut narrowed = page(releases(&[1]), (3, 0, 0));
    narrowed.count.narrowed = Some(BridgeNarrowedCount { shown: 1, total: 3 });
    fixtures.pages.set(filtered.clone(), vec![Ok(narrowed)]);
    changes(&mut fixtures, request(), filtered.clone(), Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.open_menu();
    stage.counted(import_list_view_change("choose a filter"), |stage| stage.click("Needs you (1)"));
    assert!(stage.lists("Release 1"));
    assert!(!stage.lists("Release 2"));
    assert!(!stage.lists("Release 3"));
    assert!(stage.lists("1 of 3"));
    assert!(stage.names("Tab").contains(&"Found, 3".to_owned()));
    let counts = [format!("{:?}", request()), format!("{filtered:?}")];
    assert_eq!(stage.calls("subscribe_list_count"), counts);
    let change = (request(), filtered, Vec::<Vec<u8>>::new());
    assert_eq!(stage.calls("view_change"), [format!("{change:?}")]);
    stage.finish();
}
