//! A command of the list or the selection that waits for a change to a folder which core then
//! refuses: the folders it selects and the alert it shows.

use bae_gpui_app_host::folder_fixtures::{Reads, FIRST, SECOND};
use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeError, BridgeMetadataPresentation};
use bae_gpui_work_budgets::{
    import_selection_show_refused_folder, import_selection_show_refused_folders,
};
use gpui::TestAppContext;

use super::{import_pane_lookup_tests::key, section_stage::SectionStage};

const FIELD: &str = "set_candidate_edit_field";
const RUN: &str = "run_selection_action";

/// What the field's own alert says of its refused write.
const FIELD_REFUSED: &str = "Could not save that change: Something went wrong with your settings.";
const EACH_REFUSED: &str = "bae could not save a change in each of the selected folders, so it \
                            did not continue. Select a folder by itself to check it.";
const ONE_REFUSED: &str = "bae could not save a change in one of the selected folders, so it did \
                           not change the metadata of any of them.";

/// Has the pane of the folder at `key` show its draft, and types into its album title, while core
/// owes the answer to each title it is sent.
fn type_title(stage: &mut SectionStage, key: &[u8]) {
    stage.select(&[key]);
    stage.answer(Reads::draft(key, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(FIELD);
    stage.window.click("album-title");
    stage.settle();
    stage.window.visual.simulate_input("2");
}

/// [`type_title`], with Return, which sends the title.
fn send_title(stage: &mut SectionStage, key: &[u8]) {
    type_title(stage, key);
    stage.window.visual.simulate_keystrokes("enter");
    stage.settle();
}

fn refuse_title(stage: &SectionStage) {
    stage.app.host.line.refuse_next(FIELD, BridgeError::config("The disk is full"));
}

/// Core refuses the title it owes the answer of.
fn answer_refused(stage: &mut SectionStage) {
    refuse_title(stage);
    stage.app.host.line.release(FIELD);
    stage.settle();
}

/// Core refuses both of the titles it owes the answers of.
fn answer_both_refused(stage: &mut SectionStage) {
    refuse_title(stage);
    stage.app.host.line.release(FIELD);
    stage.app.cx.run_until_parked();
    assert!(stage.app.host.line.hand_on_next(), "core owes the first title's answer");
    stage.app.cx.run_until_parked();
    refuse_title(stage);
    stage.settle();
}

fn selected(stage: &SectionStage) -> Vec<Vec<u8>> {
    stage
        .selection
        .read_with(&stage.app.cx, |selection, _| selection.keys().iter().cloned().collect())
}

/// Checks that the window's alert shows `lines` one after another, and no other.
fn assert_errors(stage: &mut SectionStage, lines: &[&str]) {
    for line in lines {
        assert_eq!(stage.error().as_deref(), Some(*line));
        stage.dismiss_error();
    }
    assert_eq!(stage.error(), None);
}

/// Picks *Clear metadata* in the pane for both folders, and confirms.
fn clear_both(stage: &mut SectionStage) {
    stage.click("Clear metadata", "bulk-clear-metadata", 1);
    stage.click("Confirm", "alert-answer-0", 1);
}

#[gpui::test]
async fn a_selections_import_selects_the_folder_whose_change_core_refused(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Import]).await;
    send_title(&mut stage, FIRST);
    stage.select(&[FIRST, SECOND]);
    stage.click("Import", "bulk-import", 1);
    assert_eq!(stage.calls(RUN), Vec::<String>::new());

    stage.counted(import_selection_show_refused_folder(), answer_refused);

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn a_selections_import_selects_both_refused_folders_and_says_so(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Import]).await;
    send_title(&mut stage, FIRST);
    send_title(&mut stage, SECOND);
    stage.select(&[FIRST, SECOND]);
    stage.click("Import", "bulk-import", 1);

    stage.counted(import_selection_show_refused_folders(), answer_both_refused);

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec(), SECOND.to_vec()]);
    // The two fields' alerts say the same words, so they show as one.
    assert_errors(&mut stage, &[FIELD_REFUSED, EACH_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn a_clear_over_a_selection_that_a_refused_change_stops_says_that_no_folder_changed(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::ClearMetadata]).await;
    send_title(&mut stage, FIRST);
    stage.select(&[FIRST, SECOND]);
    clear_both(&mut stage);

    stage.counted(import_selection_show_refused_folder(), answer_refused);

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    assert_errors(&mut stage, &[FIELD_REFUSED, ONE_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn a_cancelled_clear_counts_as_no_refusal(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::ClearMetadata]).await;
    stage.select(&[FIRST, SECOND]);
    stage.app.host.line.hold(RUN);
    clear_both(&mut stage);
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    // The pane's own clear waits behind the selection's.
    stage.window.click("release-editor-identify-metadata");
    stage.settle();
    stage.window.click("menu-line-1");
    stage.settle();
    stage.click("Confirm", "alert-answer-0", 1);
    assert_eq!(stage.calls("clear_candidate_metadata"), Vec::<String>::new());
    stage.select(&[FIRST, SECOND]);

    stage.window.click("bulk-cancel");
    stage.settle();

    assert_eq!(stage.calls("clear_candidate_metadata"), [key()]);
    stage.app.host.line.release(RUN);
    stage.finish();
}

#[gpui::test]
async fn a_cancelled_skip_leaves_the_rows_selected(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Skip]).await;
    send_title(&mut stage, FIRST);
    stage.select(&[FIRST, SECOND]);
    stage.click("Skip", "bulk-skip", 1);

    stage.window.click("bulk-cancel");
    stage.settle();
    answer_refused(&mut stage);

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec(), SECOND.to_vec()]);
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn a_rows_skip_does_nothing_when_core_refuses_another_folders_field(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::listing_first_offering(BridgeCandidateAction::Skip, &[]).await;
    type_title(&mut stage, SECOND);

    stage.pick_from_the_row_menu();
    answer_refused(&mut stage);

    assert_eq!(stage.calls(FIELD).len(), 1);
    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn an_import_sends_nothing_behind_a_rows_clear_that_another_folders_field_stopped(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::listing_first(&[]).await;
    type_title(&mut stage, SECOND);
    stage.clear_from_the_row_menu();
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.click("Import", "release-editor-identify-import", 0);

    answer_refused(&mut stage);

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}
