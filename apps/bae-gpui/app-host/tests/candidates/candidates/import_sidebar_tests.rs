//! What a row of the sidebar opens, and what the sidebar gives the window around it.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{
    BridgeImportListItem, BridgeImportListReveal, BridgeImportedRelease, BridgeTriageImportStatus,
};
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::import_list_add_discogs_key;
use gpui::{Modifiers, MouseButton, MouseDownEvent, TestAppContext};

use super::sidebar_stage::{answered, found_releases, page, release_key, releases, SidebarStage};

#[gpui::test]
async fn a_reveal_selects_its_folder(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let answer = BridgeImportListReveal { request: request(), position: 2 };
    fixtures.reveal.set((request(), release_key(3)), vec![Ok(Some(answer))]);
    let stage = SidebarStage::open(fixtures).await;
    stage.app.cx.update(|cx| {
        stage.ui.update(cx, |ui, cx| ui.navigate_to_import_candidate(release_key(3), cx));
    });
    stage.app.settle().unwrap();
    assert_eq!(stage.selected(), [String::from_utf8(release_key(3)).unwrap()]);
    stage.finish();
}

#[gpui::test]
async fn add_discogs_key_opens_the_import_settings(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.show_empty_state();
    stage.counted(import_list_add_discogs_key(), |stage| {
        stage.click_named("Add Discogs key…");
    });
    let page = stage.settings.read_with(&stage.app.cx, |settings, _| settings.selected_page());
    assert_eq!(page, SettingsPage::Import);
    assert_eq!(*stage.asked.borrow(), ["settings"]);
    stage.finish();
}

#[gpui::test]
async fn a_double_press_opens_an_imported_rows_album(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let mut rows = releases(&[1]);
    let BridgeImportListItem::Candidate { row, .. } = &mut rows[0] else {
        unreachable!("a release is a candidate");
    };
    row.import_status = Some(BridgeTriageImportStatus::Complete {
        release: BridgeImportedRelease { album_id: "album".into(), release_id: "pressing".into() },
    });
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(page(rows, (1, 0, 0)))]);
    let mut stage = SidebarStage::open(fixtures).await;
    let position = stage.painted("Release 1").center();
    stage.click("Release 1");
    stage.counted(answered("open an imported release's album", 0), |stage| {
        stage.window.visual.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
    });
    let asked = stage.ui.read_with(&stage.app.cx, |ui, _| ui.album_request());
    let asked = asked.expect("the album is asked for");
    assert_eq!(asked.album_id, "album");
    assert_eq!(asked.chosen_release_id.as_deref(), Some("pressing"));
    stage.finish();
}
