//! The import list's tabs, order and filter text.

use bae_gpui_app_host::{import_fixtures::request, FakeApp};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeImportListOrder, BridgeTriageTab};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::{
    import_list_open, import_list_tab, import_list_typing, import_list_view_change,
};
use gpui::TestAppContext;

use super::{
    import_rows::names,
    sidebar_stage::{changes, found_releases, on_tab, page, release_key, releases, SidebarStage},
};

/// Which of the three releases `window` paints.
fn found(window: &mut HarnessWindow) -> [bool; 3] {
    let painted = window.painted_texts();
    ["Release 1", "Release 2", "Release 3"]
        .map(|release| painted.iter().any(|(words, _)| words == release))
}

mod opens_import {
    use super::*;

    #[gpui::test]
    async fn the_list_opens_on_found(_cx: &mut TestAppContext) {
        let mut stage = SidebarStage::open(found_releases()).await;
        assert_eq!(found(&mut stage.window), [true; 3]);
        assert!(stage.names("Tab").contains(&"Found, 3".to_owned()));
        assert_eq!(stage.calls("view_change"), Vec::<String>::new());
        stage.finish();
    }
}

#[gpui::test]
async fn opens_import(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.import_list = found_releases();
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert_eq!(found(&mut app.window), [false; 3]);
    let counts = app.host.line.arguments("subscribe_list_count");
    let opened = format!("{:?}", request());
    assert_eq!(counts.iter().filter(|count| **count == opened).count(), 1, "{counts:?}");
    app.interaction(import_list_open(), |window| window.click("section-tab-importing"));
    assert_eq!(found(&mut app.window), [true; 3]);
    app.window.activate_accessibility();
    app.settle().unwrap();
    assert!(names(&mut app.window, "Tab").contains(&"Found, 3".to_owned()));
    assert_eq!(app.host.line.arguments("subscribe_list_count"), counts);
    assert_eq!(app.host.line.arguments("view_change"), Vec::<String>::new());
    app.finish();
}

async fn shows_the_empty(name: &'static str, tab: BridgeTriageTab) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.counted(import_list_tab("choose a tab"), |stage| stage.click(name));
    assert!(stage.lists("Nothing here yet"));
    assert!(!stage.lists("Release 1"));
    assert!(stage.names("Tab").contains(&"Found, 3".to_owned()));
    stage.assert_reads_rows(&on_tab(tab));
    stage.finish();
}

#[gpui::test]
async fn shows_imported(_cx: &mut TestAppContext) {
    shows_the_empty("Imported", BridgeTriageTab::Done).await;
}

#[gpui::test]
async fn shows_skipped(_cx: &mut TestAppContext) {
    shows_the_empty("Skipped", BridgeTriageTab::Skipped).await;
}

#[gpui::test]
async fn shows_found_again(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.click("Skipped");
    assert!(stage.lists("Nothing here yet"));
    stage.counted(import_list_tab("choose Found"), |stage| {
        stage.click("Found");
    });
    assert_eq!(found(&mut stage.window), [true; 3]);
    assert!(!stage.lists("Nothing here yet"));
    assert!(stage.names("Tab").contains(&"Found, 3".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn changes_order(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let mut reversed = request();
    reversed.view.order = BridgeImportListOrder::PathDescending;
    fixtures.pages.set(reversed.clone(), vec![Ok(page(releases(&[3, 2, 1]), (3, 0, 0)))]);
    changes(&mut fixtures, request(), reversed.clone(), Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.open_menu();
    stage.counted(import_list_view_change("change the order"), |stage| {
        stage.click("Folder name (Z–A)");
    });
    let top = |stage: &mut SidebarStage, words: &str| {
        let painted = stage.window.painted_texts();
        painted.iter().find(|(shown, _)| shown == words).expect("the row shows").1.top()
    };
    assert!(top(&mut stage, "Release 3") < top(&mut stage, "Release 1"));
    assert!(stage.names("Tab").contains(&"Found, 3".to_owned()));
    let change = (request(), reversed.clone(), Vec::<Vec<u8>>::new());
    assert_eq!(stage.calls("view_change"), [format!("{change:?}")]);
    let asked = format!("{:?}", (reversed, release_key(1)));
    let positions = stage.calls("candidate_position");
    assert!(positions.contains(&asked), "{positions:?}");
    stage.finish();
}

#[gpui::test]
async fn filters_by_text(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let mut filtered = request();
    filtered.view.filter_text = "2".into();
    let mut narrowed = page(releases(&[2]), (3, 0, 0));
    narrowed.count.narrowed = Some(bae_gpui_bae_kit::BridgeNarrowedCount { shown: 1, total: 3 });
    fixtures.pages.set(filtered.clone(), vec![Ok(narrowed)]);
    changes(&mut fixtures, request(), filtered, Vec::new());
    assert_eq!(on_tab(BridgeTriageTab::Pending), request());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click_named("Filter");
    stage.counted(import_list_typing("type in the filter"), |stage| {
        stage.window.visual.simulate_input("2");
    });
    assert_eq!(found(&mut stage.window), [false, true, false]);
    assert!(stage.lists("1 of 3"));
    stage.finish();
}
