//! Applying metadata to a found folder while one of its fields has the focus.

use bae_gpui_bae_kit::{theme::ThemeRadius, BridgeMetadataPresentation};
use bae_gpui_release_editing::FIND_ONLINE_HEIGHT;
use bae_gpui_work_budgets::{self as work_budgets, WorkBudget};
use gpui::TestAppContext;

use super::import_folder_stage::{FolderStage, Reads, FIRST};
use crate::import_fixtures::candidate_summary;

/// Replaces the title in the field with the focus by text nothing has stored yet, which core
/// stores once the field sends it.
async fn typing_a_title() -> FolderStage {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.input("Focus the album title", |input| input.click("album-title"));
    stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
    stage.type_text("T");
    stage.core_stores_next("set_candidate_edit_field", candidate_summary("T", "1987"));
    stage
}

/// The calls that store a field and that apply metadata, in the order the pane made them.
fn writes(stage: &FolderStage, applying: &'static str) -> Vec<String> {
    let calls = stage.window.app.host.line.calls().into_iter().map(|call| call.name);
    calls.filter(|name| *name == "set_candidate_edit_field" || *name == applying).collect()
}

/// Core answers with the draft the metadata was applied to.
fn answer_applied(stage: &mut FolderStage) {
    let applied = candidate_summary("Applied Album Title", "1987");
    stage.window.app.counted(WorkBudget::discrete("Core answers the draft"), |_| {
        stage.candidates.summary.answer(FIRST.to_vec(), Some(applied));
    });
    assert!(stage.fills("Applied Album Title"));
    assert!(!stage.fills("T"));
}

mod applying_metadata_replaces_the_focused_field {
    use super::*;

    #[gpui::test]
    async fn from_the_files(_cx: &mut TestAppContext) {
        let mut stage = typing_a_title().await;

        let budget = work_budgets::import_pane_leave_field_for_metadata_menu();
        stage.window.counted(budget, |input| input.click("release-editor-identify-metadata"));
        assert!(stage.fills("T"));
        stage.window.input("Reset to file metadata", |input| input.click("menu-line-0"));
        stage.confirm();

        assert_eq!(
            writes(&stage, "read_candidate_file_tags"),
            ["set_candidate_edit_field", "read_candidate_file_tags"]
        );
        answer_applied(&mut stage);
        stage.finish();
    }

    #[gpui::test]
    async fn from_a_pick(_cx: &mut TestAppContext) {
        let mut stage = typing_a_title().await;

        stage.open_find_online("Search", "release-editor-identify-search");
        stage.window.input("Back to identification", |input| input.click("find-online-automatic"));
        stage.pick_a_pressing();

        assert_eq!(
            writes(&stage, "select_candidate_release"),
            ["set_candidate_edit_field", "select_candidate_release"]
        );
        let head = Reads::draft(FIRST, "", BridgeMetadataPresentation::Draft).head;
        stage.window.app.counted(WorkBudget::discrete("The pick is stored"), |_| {
            stage.candidates.head.answer(FIRST.to_vec(), Some(head));
        });
        answer_applied(&mut stage);
        stage.finish();
    }
}

/// Find online takes the release card's place in the editor, on a card as that one is.
#[gpui::test]
async fn find_online_has_a_card_of_its_own(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.open_find_online("Search", "release-editor-identify-search");

    let carded = stage.window.input.visual.update(|window, _| {
        let scale = window.scale_factor();
        let (height, corner) = (FIND_ONLINE_HEIGHT.scale(scale), ThemeRadius::CARD.scale(scale));
        let quads = window.painted_quads();
        quads
            .iter()
            .any(|quad| quad.bounds.size.height == height && quad.corner_radii.top_left == corner)
    });

    assert!(carded, "Find online stands on no card");
    stage.finish();
}
