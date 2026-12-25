//! What waits while core owes an answer to a command of the import list, a *Clear metadata* or a
//! *Reset to file metadata*, or to a field's text.

use bae_gpui_app_host::folder_fixtures::{Reads, FIRST, SECOND};
use bae_gpui_app_test_support::click;
use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeError, BridgeMetadataPresentation};
use bae_gpui_work_budgets::import_command_answer;
use gpui::{Modifiers, MouseButton, TestAppContext};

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

/// The section showing the draft of the folder at [`FIRST`], whose list row offers `action`,
/// while core owes each answer to it.
async fn showing_a_listed_draft(action: BridgeCandidateAction, refused: &[&[u8]]) -> SectionStage {
    let mut stage = SectionStage::listing_first_offering(action, refused).await;
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(RUN);
    stage
}

/// The section after the person ran `action` from the row of the folder at [`FIRST`] and then
/// pressed *Import* in its pane.
async fn changed_from_its_row(action: BridgeCandidateAction, refused: &[&[u8]]) -> SectionStage {
    let mut stage = showing_a_listed_draft(action, refused).await;
    stage.confirm_from_the_row_menu();
    import_while_owed(&mut stage);
    stage
}

mod an_import_waits_for_a_list_action {
    use super::*;

    #[gpui::test]
    async fn clear_metadata(_cx: &mut TestAppContext) {
        let mut stage = changed_from_its_row(BridgeCandidateAction::ClearMetadata, &[]).await;

        answer(&mut stage);

        assert_eq!(stage.calls("start_import"), [key()]);
        stage.finish();
    }

    #[gpui::test]
    async fn reset_to_file_metadata(_cx: &mut TestAppContext) {
        let mut stage = changed_from_its_row(BridgeCandidateAction::ResetToFileMetadata, &[]).await;

        stage.counted(import_command_answer("core answers the reset"), answer);

        assert_eq!(stage.calls("start_import"), [key()]);
        stage.finish();
    }
}

mod an_import_after_a_refused_list_action_sends_nothing {
    use super::*;

    #[gpui::test]
    async fn clear_metadata(_cx: &mut TestAppContext) {
        let mut stage = changed_from_its_row(BridgeCandidateAction::ClearMetadata, &[FIRST]).await;

        answer(&mut stage);

        assert_eq!(stage.calls("start_import"), Vec::<String>::new());
        // The window's alert says why the import did not start.
        assert_eq!(stage.error(), Some("Folder: The import could not be completed.".into()));
        stage.finish();
    }

    #[gpui::test]
    async fn reset_to_file_metadata(_cx: &mut TestAppContext) {
        let mut stage =
            changed_from_its_row(BridgeCandidateAction::ResetToFileMetadata, &[FIRST]).await;

        stage.counted(import_command_answer("core fails the reset"), answer);

        assert_eq!(stage.calls("start_import"), Vec::<String>::new());
        assert_eq!(stage.error(), Some("Folder: The import could not be completed.".into()));
        stage.finish();
    }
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
async fn a_selection_action_that_may_not_start_sends_nothing(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::listing_first(&[]).await;
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(FIELD);
    stage.app.host.line.refuse_next(FIELD, BridgeError::internal("the title would not save"));
    stage.window.click("album-title");
    stage.window.visual.simulate_input("2");

    stage.confirm_from_the_row_menu();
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

/// Types `title` over the album title of the shown draft and sends it with Return.
fn send_title(stage: &mut SectionStage, title: &str) {
    stage.window.click("album-title");
    stage.settle();
    stage.window.shortcut("ctrl-a");
    stage.window.type_text(title);
    stage.window.shortcut("enter");
    stage.settle();
}

#[gpui::test]
async fn a_title_typed_during_a_list_action_is_written_after_it(_cx: &mut TestAppContext) {
    let mut stage = showing_a_listed_draft(BridgeCandidateAction::ClearMetadata, &[]).await;
    stage.confirm_from_the_row_menu();
    send_title(&mut stage, "Edited Album Title");
    assert_eq!(stage.calls(FIELD), Vec::<String>::new());

    stage.counted(import_command_answer("core answers the clear"), answer);

    assert_eq!(stage.calls(FIELD).len(), 1);
    assert!(stage.fills("Edited Album Title"));
    stage.finish();
}

#[gpui::test]
async fn a_title_retyped_during_a_list_action_is_written_after_it(_cx: &mut TestAppContext) {
    let mut stage = showing_a_listed_draft(BridgeCandidateAction::ClearMetadata, &[]).await;
    stage.app.host.line.hold(FIELD);
    send_title(&mut stage, "First Title");
    stage.confirm_from_the_row_menu();
    send_title(&mut stage, "Second Title");
    assert_eq!(stage.calls(RUN), Vec::<String>::new());

    stage.app.host.line.release(FIELD);
    stage.settle();
    assert_eq!(stage.calls(RUN).len(), 1);
    assert_eq!(stage.calls(FIELD).len(), 1);
    stage.counted(import_command_answer("core answers the clear"), answer);

    let calls = stage.calls(FIELD);
    assert_eq!(calls.len(), 2);
    assert!(calls[1].contains("Second Title"), "{calls:?}");
    assert!(stage.fills("Second Title"));
    stage.finish();
}

#[gpui::test]
async fn an_import_pressed_as_a_list_action_is_confirmed_waits(_cx: &mut TestAppContext) {
    let mut stage = showing_a_listed_draft(BridgeCandidateAction::ClearMetadata, &[]).await;
    stage.pick_from_the_row_menu();
    let [confirm, import] = ["alert-answer-0", "release-editor-identify-import"]
        .map(|id| stage.window.visual.debug_bounds(id).expect("the control is drawn").center());

    // The alert covers the pane, so the pane takes the press in the turn after the
    // confirmation, before the app's tasks run.
    for position in [confirm, import] {
        stage.window.visual.update(|window, cx| {
            click(position, MouseButton::Left, Modifiers::none(), 1, window, cx);
        });
    }
    assert_eq!(stage.calls(RUN), Vec::<String>::new(), "the action has not reached core");
    stage.settle();
    assert_eq!(stage.calls(RUN).len(), 1);
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    stage.counted(import_command_answer("core answers the clear"), answer);

    assert_eq!(stage.calls("start_import"), [key()]);
    stage.finish();
}
