//! Storage actions started from an album's page.

use bae_gpui_app_host::storage_fixtures::release_band;
use bae_gpui_bae_kit::{BridgeError, BridgeReleaseStorageAction, BridgeReleaseStorageState};
use bae_gpui_work_budgets::{album_page_in_grid, album_page_press};
use gpui::TestAppContext;

use super::stage::{page, PageStage};
use crate::grid_fixture::Albums;

#[gpui::test]
async fn closing_the_page_leaves_the_pin_queuing(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |library| {
        let refusal = BridgeError::config("Test pin refusal");
        library.answer_downloads(|answers| answers.pin = Some(Err(refusal)));
    })
    .await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    let state = BridgeReleaseStorageState::InStorage { pinned: false };
    let band = release_band(state, &[BridgeReleaseStorageAction::Pin]);
    stage.manage_storage("release-4", band, Vec::new());
    stage.grid.line.hold("queue_pin_releases");
    stage.within(album_page_in_grid("Press Pin", 0), |stage| {
        stage.grid.click("storage-pin");
    });
    assert_eq!(stage.calls("queue_pin_releases"), [r#"["release-4"]"#]);

    stage.within(album_page_press("Close the page", 0), |stage| stage.close_elsewhere());
    assert!(stage.grid.bounds("storage-done").is_none());
    stage.within(album_page_press("Show why the pin failed", 1), |stage| {
        stage.grid.line.release("queue_pin_releases");
        stage.grid.settle();
    });

    assert_eq!(stage.alert_title().as_deref(), Some("Transfer failed"));
    stage.finish();
}
