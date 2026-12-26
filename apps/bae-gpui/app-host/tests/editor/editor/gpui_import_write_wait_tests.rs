//! Import pressed in a found folder's pane while core owes the answer to a write of a field, of
//! a sheet's place or binding, or of the cover.

use std::collections::BTreeSet;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeMetadataPresentation, BridgePaneOutcome, BridgeTrackSide,
    BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{
    gpui_import_command_wait_tests::{clear, linked, unlink},
    gpui_import_folder_tests::{
        drop_on_the_cover, over, sheet, sheet_sides, take_the_picture, unreadable,
    },
    import_folder_stage::{FolderStage, Reads, FIRST, SECOND},
    release_table_fixtures::{one_side, track_row},
};
use crate::{import_fixtures::candidate_summary, test_strings::strings_in};

#[gpui::test]
async fn an_import_waits_for_the_field_to_be_stored(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    for _ in 0..2 {
        stage.importer.failures.lock().unwrap().push_back(unreadable());
    }

    stage.window.input("Focus the album title", |input| input.click("album-title"));
    stage.type_text(" Two");
    stage.window.input("Import", |input| input.click("release-editor-identify-import"));

    // Core refused the field's text, so nothing imports and the person hears why.
    assert_eq!(stage.calls("set_candidate_edit_field").len(), 1);
    assert!(stage.imported.borrow().is_empty());
    let refused = with_reason(NOT_SAVED);
    assert_eq!(*stage.errors.borrow(), std::slice::from_ref(&refused));

    // The field was left and still shows the text, which the next press sends again.
    stage.window.input("Import again", |input| input.click("release-editor-identify-import"));
    assert_eq!(stage.calls("set_candidate_edit_field").len(), 2);
    assert!(stage.imported.borrow().is_empty());
    assert_eq!(*stage.errors.borrow(), [refused.clone(), refused]);

    stage.core_stores_next(FIELD, candidate_summary("Northern Sound Two", "1987"));
    let budget = WorkBudget::discrete("Import once core stores it").allow_draws(
        4,
        "GPUI draws the press, the release, and two frames for the new title of the draft core \
         stores",
    );
    stage.window.counted(budget, |input| input.click("release-editor-identify-import"));
    assert_eq!(stage.calls("set_candidate_edit_field").len(), 3);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// The alert's line for what `failed` when core refused it with [`unreadable`].
pub(super) fn with_reason(failed: &str) -> String {
    let reason = unreadable().localized_line(&strings_in("en-US")).expect("the failure is worded");
    format!("{failed}: {reason}")
}

pub(super) const NOT_SAVED: &str = "Could not save that change";

/// Makes `change`, whose write `name` core owes the answer to, and then presses Import.
pub(super) fn import_while_owed(stage: &mut FolderStage, name: &str, change: fn(&mut FolderStage)) {
    stage.window.app.host.line.hold(name);
    change(stage);
    stage.window.input("Import", |input| input.click("release-editor-identify-import"));
    assert_eq!(stage.calls(name).len(), 1);
    assert!(stage.imported.borrow().is_empty());
}

/// Core answers the write `name`, whose answer it owes.
pub(super) fn answer_owed_write(stage: &mut FolderStage, name: &str) {
    let line = stage.window.app.host.line.clone();
    stage.window.app.counted(WorkBudget::discrete("Core answers the write"), |_| {
        line.release(name);
    });
}

const FIELD: &str = "set_candidate_edit_field";

/// Types into the album title, which keeps the focus.
pub(super) fn change_the_album_title(stage: &mut FolderStage) {
    stage.window.input("Focus the album title", |input| input.click("album-title"));
    stage.type_text("2");
}

/// Presses Import while core still owes the answer to the write of the field with the focus.
async fn importing_while_the_write_is_owed() -> FolderStage {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    import_while_owed(&mut stage, FIELD, change_the_album_title);
    stage
}

#[gpui::test]
async fn a_second_press_while_the_field_is_stored_imports_once(_cx: &mut TestAppContext) {
    let mut stage = importing_while_the_write_is_owed().await;

    stage.window.input("Import again", |input| input.click("release-editor-identify-import"));
    answer_owed_write(&mut stage, FIELD);

    assert_eq!(stage.calls("set_candidate_edit_field").len(), 1);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn leaving_the_folder_while_the_field_is_stored_imports_nothing(_cx: &mut TestAppContext) {
    let mut stage = importing_while_the_write_is_owed().await;

    let pane = stage.pane.clone();
    stage.window.app.counted(WorkBudget::discrete("Another folder is selected"), |app| {
        app.cx.update(|cx| {
            let (keys, second) = (BTreeSet::from([SECOND.to_vec()]), SECOND.to_vec());
            pane.update(cx, |pane, cx| pane.take_selection(&keys, Some(second), cx));
        });
    });
    answer_owed_write(&mut stage, FIELD);

    assert!(stage.imported.borrow().is_empty());
    stage.finish();
}

#[gpui::test]
async fn an_import_pressed_while_the_shown_folder_is_read_again_runs(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    stage.select(SECOND);
    stage.select(FIRST);
    import_while_owed(&mut stage, FIELD, change_the_album_title);

    let again = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    stage.answer_all_but_left_out(again);
    let swapped = WorkBudget::discrete("The last read answers while the import waits");
    stage.window.app.counted(swapped, |_| stage.candidates.left_out.answer(FIRST.to_vec(), None));
    answer_owed_write(&mut stage, FIELD);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// Puts the sheet of the draft's table on the second disc.
pub(super) fn place_the_sheet(stage: &mut FolderStage) {
    stage.window.input("Open the sides and discs", |input| input.click("sheet-place-disc.cue"));
    stage.window.input("Pick Disc 2", |input| input.click("menu-line-1"));
}

/// Gives the sheet of the draft's table its audio.
pub(super) fn bind_the_sheet(stage: &mut FolderStage) {
    stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
    stage.window.input("Pick the container", |input| input.click("menu-line-0"));
}

/// The pane's changes that core got, in their order, of those `names` name.
fn sent(stage: &FolderStage, names: &[&str]) -> Vec<String> {
    let calls = stage.window.app.host.line.calls().into_iter();
    calls.map(|call| call.name).filter(|name| names.contains(&name.as_str())).collect()
}

#[gpui::test]
async fn a_title_typed_after_a_command_is_written_after_it(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    stage.window.app.host.line.hold("set_sheet_place");
    place_the_sheet(&mut stage);
    clear(&mut stage);
    stage.window.input("Focus the album title", |input| input.click("album-title"));
    stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
    stage.type_text("Harbor Lights");
    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));
    let writes = ["set_sheet_place", "clear_candidate_metadata", FIELD];
    assert_eq!(sent(&stage, &writes), writes[..1]);

    answer_owed_write(&mut stage, "set_sheet_place");

    assert_eq!(sent(&stage, &writes), writes);
    assert!(stage.fills("Harbor Lights"));
    stage.finish();
}

/// What waits on a track's edit hears that it is stored only once core answered it.
#[gpui::test]
async fn a_track_edit_answers_once_core_stored_it(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    import_while_owed(&mut stage, "change_candidate_track", |stage| {
        stage.window.input("Focus the track's title", |input| input.click("track-title-track-1"));
        stage.type_text(" Two");
    });

    answer_owed_write(&mut stage, "change_candidate_track");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_sheet_placement(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    import_while_owed(&mut stage, "set_sheet_place", place_the_sheet);

    answer_owed_write(&mut stage, "set_sheet_place");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_refused_sheet_placement_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    stage.window.app.host.line.refuse_next("set_sheet_place", unreadable());
    import_while_owed(&mut stage, "set_sheet_place", place_the_sheet);

    answer_owed_write(&mut stage, "set_sheet_place");

    assert!(stage.imported.borrow().is_empty());
    assert_eq!(
        *stage.errors.borrow(),
        [with_reason("Could not change which side or disc disc.cue is on")]
    );
    stage.finish();
}

#[gpui::test]
async fn a_sheet_placement_goes_after_the_field_and_the_import_after_both(
    _cx: &mut TestAppContext,
) {
    let mut stage = over(sheet_sides()).await;
    stage.window.app.host.line.hold("set_sheet_place");
    import_while_owed(&mut stage, FIELD, |stage| {
        change_the_album_title(stage);
        place_the_sheet(stage);
    });
    assert!(stage.calls("set_sheet_place").is_empty());

    answer_owed_write(&mut stage, FIELD);
    assert_eq!(stage.calls("set_sheet_place").len(), 1);
    assert!(stage.imported.borrow().is_empty());
    answer_owed_write(&mut stage, "set_sheet_place");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn text_typed_after_a_sheet_placement_does_not_hold_it_back(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    import_while_owed(&mut stage, FIELD, |stage| {
        change_the_album_title(stage);
        place_the_sheet(stage);
        change_the_album_title(stage);
    });

    answer_owed_write(&mut stage, FIELD);

    assert_eq!(stage.calls("set_sheet_place").len(), 1);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// The pane over a draft whose table is cut by a sheet that has no audio yet.
pub(super) async fn over_an_unbound_sheet() -> FolderStage {
    let unbound =
        vec![BridgeTrackTableRun::Sheet { sheet: sheet(false), rows: vec![track_row(1)] }];
    over(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs: unbound }]).await
}

#[gpui::test]
async fn an_import_waits_for_a_sheet_binding(_cx: &mut TestAppContext) {
    let mut stage = over_an_unbound_sheet().await;
    import_while_owed(&mut stage, "set_sheet_binding", bind_the_sheet);

    answer_owed_write(&mut stage, "set_sheet_binding");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_refused_sheet_binding_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = over_an_unbound_sheet().await;
    stage.window.app.host.line.refuse_next("set_sheet_binding", unreadable());
    import_while_owed(&mut stage, "set_sheet_binding", bind_the_sheet);

    answer_owed_write(&mut stage, "set_sheet_binding");

    assert!(stage.imported.borrow().is_empty());
    assert_eq!(*stage.errors.borrow(), [with_reason("Could not change what disc.cue describes")]);
    stage.finish();
}

fn drop_a_cover(stage: &mut FolderStage) {
    take_the_picture(stage);
    drop_on_the_cover(stage);
}

#[gpui::test]
async fn a_refused_cover_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.refuse_next("set_candidate_cover", unreadable());
    import_while_owed(&mut stage, "set_candidate_cover", drop_a_cover);

    answer_owed_write(&mut stage, "set_candidate_cover");

    assert!(stage.imported.borrow().is_empty());
    assert_eq!(*stage.errors.borrow(), [with_reason("Could not change the cover")]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_dropped_cover(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    import_while_owed(&mut stage, "set_candidate_cover", drop_a_cover);

    answer_owed_write(&mut stage, "set_candidate_cover");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// Drops a picture on the first folder's cover, whose write core owes the answer to, and shows
/// the second folder.
async fn leaving_a_folder_whose_cover_is_owed() -> FolderStage {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold("set_candidate_cover");
    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);
    stage.select(SECOND);
    stage.answer(Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft));
    stage
}

mod an_import_ignores_another_folders_write {
    use super::*;

    #[gpui::test]
    async fn owed_cover(_cx: &mut TestAppContext) {
        let mut stage = leaving_a_folder_whose_cover_is_owed().await;

        stage.window.input("Import", |input| input.click("release-editor-identify-import"));

        assert_eq!(*stage.imported.borrow(), [SECOND.to_vec()]);
        answer_owed_write(&mut stage, "set_candidate_cover");
        stage.finish();
    }

    #[gpui::test]
    async fn refused_unlink(_cx: &mut TestAppContext) {
        let mut stage = linked().await;
        stage.importer.outcomes.lock().unwrap().push_back(Ok(BridgePaneOutcome::Failed));
        stage.window.app.host.line.hold("unlink_candidate_release");
        unlink(&mut stage);
        stage.select(SECOND);
        stage.answer(Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft));
        stage.window.input("Import", |input| input.click("release-editor-identify-import"));
        assert_eq!(*stage.imported.borrow(), [SECOND.to_vec()]);

        answer_owed_write(&mut stage, "unlink_candidate_release");

        assert_eq!(*stage.imported.borrow(), [SECOND.to_vec()]);
        assert!(stage.errors.borrow().is_empty());
        stage.finish();
    }
}

#[gpui::test]
async fn an_import_waits_for_the_cover_of_a_folder_left_and_shown_again(_cx: &mut TestAppContext) {
    let mut stage = leaving_a_folder_whose_cover_is_owed().await;
    stage.select(FIRST);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));

    stage.window.input("Import", |input| input.click("release-editor-identify-import"));
    assert!(stage.imported.borrow().is_empty());
    answer_owed_write(&mut stage, "set_candidate_cover");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// Types into the album title and stores it with Return, core owing the answer to the write,
/// then shows the second folder and the first again.
async fn returning_to_a_folder_whose_change_is_owed() -> FolderStage {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold(FIELD);
    type_an_album_title(&mut stage);
    stage.select(SECOND);
    stage.answer(Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft));
    stage.select(FIRST);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage
}

/// Types into the album title and sends the text with Return.
pub(super) fn type_an_album_title(stage: &mut FolderStage) {
    change_the_album_title(stage);
    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));
}

#[gpui::test]
async fn an_import_waits_for_a_change_of_a_folder_left_and_shown_again(_cx: &mut TestAppContext) {
    let mut stage = returning_to_a_folder_whose_change_is_owed().await;

    stage.window.input("Import", |input| input.click("release-editor-identify-import"));
    assert!(stage.imported.borrow().is_empty());
    answer_owed_write(&mut stage, FIELD);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_change_after_returning_to_a_folder_follows_the_one_core_owes(_cx: &mut TestAppContext) {
    let mut stage = returning_to_a_folder_whose_change_is_owed().await;

    type_an_album_title(&mut stage);
    assert_eq!(stage.calls(FIELD).len(), 1);
    answer_owed_write(&mut stage, FIELD);

    assert_eq!(stage.calls(FIELD).len(), 2);
    stage.finish();
}
