//! What the pane shows and takes while the person moves between two folders.

use bae_gpui_bae_kit::{BridgeCandidateTracks, BridgeMetadataPresentation};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{
    gpui_import_folder_tests::{searching, PICK, PRESSING},
    import_folder_stage::{owe_identify, FolderStage, Reads, FIRST, SECOND},
    release_table_fixtures::{one_side, track_row},
};

#[gpui::test]
async fn a_return_to_the_shown_folder_shows_its_new_tracks(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.select(SECOND);
    stage.select(FIRST);

    let mut again = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    let mut row = track_row(1);
    row.track.title = "Renamed Track".into();
    again.tracks = Some(BridgeCandidateTracks { sides: one_side(vec![row]) });
    stage.answer_all_but_left_out(again);
    let swapped = WorkBudget::discrete("The last read answers");
    stage.window.app.counted(swapped, |_| stage.candidates.left_out.answer(FIRST.to_vec(), None));

    assert!(stage.fills("Renamed Track"));
    assert!(!stage.fills("Track Title 2"));
    stage.finish();
}

#[gpui::test]
async fn a_previous_folders_controls_are_off_until_the_next_ones_reads_answer(
    _cx: &mut TestAppContext,
) {
    let mut stage = FolderStage::showing_a_draft().await;
    let folders = vec![b"/watch/first".to_vec()];
    stage.importer.source_folders.lock().unwrap().set(FIRST.to_vec(), vec![Ok(folders.clone())]);
    stage.select(SECOND);
    stage.answer_all_but_left_out(Reads::draft(
        SECOND,
        "Southern Sound",
        BridgeMetadataPresentation::Draft,
    ));

    stage.window.input("Press the previous folder's Import", |input| {
        input.click("release-editor-identify-import")
    });
    stage.window.input("Press the previous folder's title", |input| input.click("album-title"));
    stage.type_text("Typed");
    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));
    assert!(stage.imported.borrow().is_empty());
    assert!(stage.calls("set_candidate_edit_field").is_empty());
    assert!(stage.fills("Northern Sound"));

    // The folder's line and its pictures still work.
    stage.window.input("Show in file manager", |input| input.click("import-folder-line-show"));
    assert_eq!(*stage.shown.borrow(), folders);
    stage.window.input("Open the picture", |input| input.click("import-image-button-cover.jpg"));
    assert_eq!(*stage.opened.borrow(), ["cover.jpg"]);

    let swapped = WorkBudget::discrete("The last read answers")
        .allow_draws(3, "GPUI draws the new folder and then its picture");
    stage.window.app.counted(swapped, |_| {
        stage.candidates.left_out.answer(SECOND.to_vec(), None);
    });
    stage.window.input("Press Import", |input| input.click("release-editor-identify-import"));
    assert_eq!(*stage.imported.borrow(), [SECOND.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn find_online_keeps_the_previous_folders_results_until_the_next_ones_reads_answer(
    _cx: &mut TestAppContext,
) {
    let mut stage = searching().await;
    let folders = vec![b"/watch/second".to_vec()];
    stage.importer.source_folders.lock().unwrap().set(SECOND.to_vec(), vec![Ok(folders.clone())]);
    // The second folder's pane shows, while its identification is still being read.
    stage.select(SECOND);
    let second = Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::FindOnline);
    stage.answer_all_but_left_out(second);
    stage.candidates.left_out.answer(SECOND.to_vec(), None);
    stage.window.app.settle().unwrap();

    assert!(stage.window.shows(PRESSING));
    stage.window.input("Press the previous folder's match", |input| input.click(PRESSING));
    assert!(stage.calls(PICK).is_empty());
    // The folder's line is the second folder's already.
    stage.window.input("Show in file manager", |input| input.click("import-folder-line-show"));
    assert_eq!(*stage.shown.borrow(), folders);

    let identify = stage.identify.clone();
    let answering = WorkBudget::discrete("Identification answers")
        .allow_draws(5, "GPUI draws each of core's five answers");
    stage.window.app.counted(answering, |_| owe_identify(&identify));
    assert!(stage.window.shows(PRESSING));
    stage.pick_a_pressing();
    assert_eq!(stage.calls(PICK).len(), 1);

    // From a draft, Find online has no folder to keep.
    let draft = Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft);
    stage.candidates.head.answer(SECOND.to_vec(), Some(draft.head));
    stage.window.app.settle().unwrap();
    stage.select(FIRST);
    let first = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::FindOnline);
    stage.answer_all_but_left_out(first);
    stage.candidates.left_out.answer(FIRST.to_vec(), None);
    stage.window.app.settle().unwrap();
    assert!(!stage.window.shows(PRESSING));
    stage.finish();
}

#[gpui::test]
async fn a_second_candidates_partial_answers_show_no_row_of_both(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.select(SECOND);
    let mut second = Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft);
    let mut row = track_row(1);
    row.track.title = "Second Track".into();
    second.tracks = Some(BridgeCandidateTracks { sides: one_side(vec![row]) });
    stage.answer_all_but_left_out(second);

    // The first folder stays whole, and takes no input.
    assert!(stage.fills("Northern Sound"));
    assert!(stage.fills("Track Title 1"));
    assert!(!stage.fills("Southern Sound"));
    assert!(!stage.fills("Second Track"));
    stage.window.input("Press the previous folder's Import", |input| {
        input.click("release-editor-identify-import")
    });
    assert!(stage.imported.borrow().is_empty());

    let swapped = WorkBudget::discrete("The last read answers")
        .allow_draws(3, "GPUI draws the new folder and then its picture");
    stage.window.app.counted(swapped, |_| {
        stage.candidates.left_out.answer(SECOND.to_vec(), None);
    });
    assert!(stage.fills("Southern Sound"));
    assert!(stage.fills("Second Track"));
    assert!(!stage.fills("Northern Sound"));
    assert!(!stage.fills("Track Title 2"));
    stage.finish();
}
