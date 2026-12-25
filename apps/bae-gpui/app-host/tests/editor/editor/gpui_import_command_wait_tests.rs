//! Import pressed in a found folder's pane while core owes the answer to a command that replaces
//! the draft.

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeMetadataPresentation, BridgePaneOutcome, BridgeReleaseRecord,
};
use gpui::TestAppContext;

use super::{
    gpui_import_folder_tests::{
        answer_owed_write, change_the_album_title, drop_on_the_cover, import_while_owed,
        take_the_picture, unreadable,
    },
    import_folder_stage::{FolderStage, Reads, FIRST},
};

const UNLINK: &str = "unlink_candidate_release";
const CLEAR: &str = "clear_candidate_metadata";
const RESET: &str = "read_candidate_file_tags";

/// The pane over a draft linked to a catalog record, which Unlink clears.
async fn linked() -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    let record = BridgeReleaseRecord {
        catalog: BridgeCatalog::MusicBrainz,
        url: "https://example.com/release".parse().expect("a valid address"),
    };
    reads.summary.as_mut().expect("a draft has a summary").records = Some(vec![record]);
    stage.answer(reads);
    stage
}

fn unlink(stage: &mut FolderStage) {
    stage.window.input("Unlink", |input| input.click("release-editor-unlink"));
}

/// Picks `line` of the Metadata menu and confirms that the draft's metadata is replaced.
fn replace_metadata(stage: &mut FolderStage, interaction: &'static str, line: &'static str) {
    stage
        .window
        .input("Open the Metadata menu", |input| input.click("release-editor-identify-metadata"));
    stage.window.input(interaction, |input| input.click(line));
    stage.confirm();
}

fn reset(stage: &mut FolderStage) {
    replace_metadata(stage, "Reset to file metadata", "menu-line-0");
}

fn clear(stage: &mut FolderStage) {
    replace_metadata(stage, "Clear metadata", "menu-line-1");
}

#[gpui::test]
async fn an_import_waits_for_an_unlink(_cx: &mut TestAppContext) {
    let mut stage = linked().await;
    import_while_owed(&mut stage, UNLINK, unlink);

    answer_owed_write(&mut stage, UNLINK);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_cleared_metadata(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    import_while_owed(&mut stage, CLEAR, clear);

    answer_owed_write(&mut stage, CLEAR);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_reset_to_file_metadata(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    import_while_owed(&mut stage, RESET, reset);

    answer_owed_write(&mut stage, RESET);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_refused_unlink_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = linked().await;
    stage.importer.outcomes.lock().unwrap().push_back(Ok(BridgePaneOutcome::Failed));
    import_while_owed(&mut stage, UNLINK, unlink);

    answer_owed_write(&mut stage, UNLINK);

    // The pane states why core refused, from what core stored.
    assert!(stage.imported.borrow().is_empty());
    assert!(stage.errors.borrow().is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_refused_clear_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.refuse_next(CLEAR, unreadable());
    import_while_owed(&mut stage, CLEAR, clear);

    answer_owed_write(&mut stage, CLEAR);

    assert!(stage.imported.borrow().is_empty());
    assert_eq!(stage.errors.borrow().len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_refused_reset_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.importer.outcomes.lock().unwrap().push_back(Ok(BridgePaneOutcome::Failed));
    import_while_owed(&mut stage, RESET, reset);

    answer_owed_write(&mut stage, RESET);

    assert!(stage.imported.borrow().is_empty());
    assert!(stage.errors.borrow().is_empty());
    stage.finish();
}

const FIELD: &str = "set_candidate_edit_field";

#[gpui::test]
async fn a_clear_goes_after_the_field_and_the_import_after_both(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold(CLEAR);
    import_while_owed(&mut stage, FIELD, |stage| {
        change_the_album_title(stage);
        clear(stage);
    });
    assert!(stage.calls(CLEAR).is_empty());

    answer_owed_write(&mut stage, FIELD);
    assert_eq!(stage.calls(CLEAR).len(), 1);
    assert!(stage.imported.borrow().is_empty());
    answer_owed_write(&mut stage, CLEAR);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_refused_field_keeps_the_clear_from_core(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.refuse_next(FIELD, unreadable());
    import_while_owed(&mut stage, FIELD, |stage| {
        change_the_album_title(stage);
        clear(stage);
    });

    answer_owed_write(&mut stage, FIELD);

    assert!(stage.calls(CLEAR).is_empty());
    assert!(stage.imported.borrow().is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_clear_goes_after_the_dropped_cover(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold("set_candidate_cover");
    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);

    clear(&mut stage);
    assert!(stage.calls(CLEAR).is_empty());
    answer_owed_write(&mut stage, "set_candidate_cover");

    assert_eq!(stage.calls(CLEAR).len(), 1);
    stage.finish();
}
