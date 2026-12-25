//! An *Import* while core owes an answer that it waits for: to a *Clear metadata* that the
//! person ran from the import list, or to a field's text.

use bae_gpui_app_host::folder_fixtures::{Reads, FIRST, SECOND};
use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeError, BridgeMetadataPresentation};
use gpui::TestAppContext;

use super::{import_pane_lookup_tests::key, section_stage::SectionStage};

const RUN: &str = "run_selection_action";
const FIELD: &str = "set_candidate_edit_field";

/// Presses *Import* in the pane of the folder at [`FIRST`] while core owes the action's answer.
fn import_while_owed(stage: &mut SectionStage) {
    assert_eq!(stage.calls(RUN).len(), 1);
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
}

/// Core answers the action it owes the answer of.
fn answer(stage: &mut SectionStage) {
    stage.app.host.line.release(RUN);
    stage.settle();
}

/// The section showing the draft of the folder at [`FIRST`], whose list row the person cleared
/// and then pressed *Import* for.
async fn cleared_from_its_row(refused: &[&[u8]]) -> SectionStage {
    let mut stage = SectionStage::listing_first(refused).await;
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(RUN);
    stage.clear_from_the_row_menu();
    import_while_owed(&mut stage);
    stage
}

#[gpui::test]
async fn an_import_waits_for_a_clear_run_from_the_folders_row(_cx: &mut TestAppContext) {
    let mut stage = cleared_from_its_row(&[]).await;

    answer(&mut stage);

    assert_eq!(stage.calls("start_import"), [key()]);
    stage.finish();
}

#[gpui::test]
async fn a_clear_refused_for_the_folder_stops_its_import(_cx: &mut TestAppContext) {
    let mut stage = cleared_from_its_row(&[FIRST]).await;

    answer(&mut stage);

    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    // The window's alert says why the import did not start.
    assert_eq!(stage.error(), Some("Folder: The import could not be completed.".into()));
    stage.finish();
}

/// The section after the person cleared both folders and then pressed *Import* in the pane of
/// the folder at [`FIRST`].
async fn cleared_both(refused: &[&[u8]]) -> SectionStage {
    let mut stage = SectionStage::listing_first(refused).await;
    stage.select(&[FIRST, SECOND]);
    stage.app.host.line.hold(RUN);
    stage.click("Clear metadata", "bulk-clear-metadata", 1);
    stage.click("Confirm", "alert-answer-0", 1);
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    import_while_owed(&mut stage);
    stage
}

#[gpui::test]
async fn an_import_waits_for_a_clear_run_over_two_folders(_cx: &mut TestAppContext) {
    let mut stage = cleared_both(&[]).await;

    answer(&mut stage);

    assert_eq!(stage.calls("start_import"), [key()]);
    stage.finish();
}

#[gpui::test]
async fn a_clear_refused_for_the_other_folder_leaves_the_import(_cx: &mut TestAppContext) {
    let mut stage = cleared_both(&[SECOND]).await;

    answer(&mut stage);

    assert_eq!(stage.calls("start_import"), [key()]);
    stage.finish();
}

#[gpui::test]
async fn a_row_clear_after_a_refused_field_sends_nothing(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::listing_first(&[]).await;
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(FIELD);
    stage.app.host.line.refuse_next(FIELD, BridgeError::internal("the title would not save"));
    stage.window.click("album-title");
    stage.window.visual.simulate_input("2");

    stage.clear_from_the_row_menu();
    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    stage.app.host.line.release(FIELD);
    stage.settle();

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    stage.finish();
}

/// Types into the album title of the folder at `key`, whose pane shows its draft. The field sends
/// nothing yet.
fn type_in_title(stage: &mut SectionStage, key: &[u8]) {
    stage.answer(Reads::draft(key, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.window.click("album-title");
    stage.settle();
    stage.window.visual.simulate_input("2");
}

#[gpui::test]
async fn a_rows_import_sends_the_text_typed_while_it_waits_for_another_folders_field(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::listing_first_offering(BridgeCandidateAction::Import, &[]).await;
    stage.app.host.line.hold(FIELD);
    stage.select(&[SECOND]);
    type_in_title(&mut stage, SECOND);
    stage.pick_from_the_row_menu();
    type_in_title(&mut stage, FIRST);
    assert_eq!(stage.calls(FIELD).len(), 1);

    stage.app.host.line.release(FIELD);
    stage.app.cx.run_until_parked();
    assert!(stage.app.host.line.hand_on_next(), "core owes the first title's answer");
    stage.app.cx.run_until_parked();

    assert_eq!(stage.calls(FIELD).len(), 2);
    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    stage.settle();
    assert_eq!(stage.calls(RUN).len(), 1);
    stage.finish();
}
