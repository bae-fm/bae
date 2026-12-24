//! What a row of the sidebar opens, and what the sidebar gives the window around it.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{
    BridgeImportListItem, BridgeImportListReveal, BridgeImportedRelease, BridgeTriageImportStatus,
};
use bae_gpui_services::settings_navigation::SettingsPage;
use gpui::{Modifiers, MouseButton, MouseDownEvent, TestAppContext};

use super::sidebar_stage::{found_releases, page, release_key, releases, SidebarStage};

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
    let sidebar = stage.sidebar();
    let invitation = stage.app.cx.update(|cx| sidebar.read(cx).empty_state(cx));
    stage.window.visual.update(|window, cx| (invitation.on_add_discogs_key)(window, cx));
    stage.app.settle().unwrap();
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
    let painted = stage.window.painted_texts();
    let row = painted.iter().find(|(words, _)| words == "Release 1").expect("the row");
    let position = row.1.center();
    stage.click("Release 1");
    stage.window.visual.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    stage.app.settle().unwrap();
    let asked = stage.ui.read_with(&stage.app.cx, |ui, _| ui.album_request());
    let asked = asked.expect("the album is asked for");
    assert_eq!(asked.album_id, "album");
    assert_eq!(asked.chosen_release_id.as_deref(), Some("pressing"));
    stage.finish();
}
