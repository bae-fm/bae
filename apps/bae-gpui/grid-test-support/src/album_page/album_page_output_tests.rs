//! Making copies of a release and managing its storage from an album's page.

use bae_gpui_app_host::storage_fixtures::{release_band, release_file};
use bae_gpui_bae_kit::BridgeReleaseStorageState;
use bae_gpui_services::file_panels::FilePanel;
use bae_gpui_work_budgets::album_page_in_grid;
use gpui::TestAppContext;

use super::stage::{page, PageStage};
use crate::grid_fixture::Albums;

async fn open() -> PageStage {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    stage
}

/// Check that the one folder panel that waits chooses an output folder.
fn assert_output_panel(stage: &PageStage) {
    let panels = stage.panels.borrow();
    assert_eq!(panels.len(), 1, "one folder panel is open");
    let panel = format!("{:?}", panels[0].0);
    assert_eq!(panel, format!("{:?}", FilePanel::output_directory(None)));
}

#[gpui::test]
async fn save_as_opens_the_folder_panel(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    // Shuffle, Play next, Add to queue, a divider, Edit…, Manage storage…, Export…, Save as….
    stage.choose("menu-line-7", 0);
    // The picker opens on Car, the format used last.
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Car"), "{words:?}");
    assert_eq!(stage.calls("subscribe_save_choice"), ["b"]);
    stage.within(album_page_in_grid("Continue to the folder", 0), |stage| {
        stage.grid.click("release-save-continue");
    });

    assert_output_panel(&stage);
    stage.finish();
}

#[gpui::test]
async fn export_opens_the_folder_panel(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    stage.choose("menu-line-6", 0);

    assert_output_panel(&stage);
    assert!(stage.calls("enqueue_export").is_empty());
    stage.finish();
}

#[gpui::test]
async fn manage_storage_opens_the_sheet(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    let band = release_band(BridgeReleaseStorageState::OnOneDevice, &[]);
    stage.manage_storage("release-4", band, vec![release_file("notes.txt")]);

    let words = stage.words();
    for text in ["Storage", "notes.txt"] {
        assert!(words.iter().any(|word| word == text), "{text} is not in {words:?}");
    }
    let asked = stage.calls("subscribe_release_files.set_request");
    assert!(asked.last().unwrap().contains("release-4"), "{asked:?}");
    stage.grid.click("storage-done");
    stage.finish();
}
