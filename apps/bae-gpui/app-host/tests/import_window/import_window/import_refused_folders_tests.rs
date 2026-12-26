//! A command of the list or the selection that waits for a change to a folder: the folders it
//! acts on, and the folders it selects and the alert it shows when core refuses the change.

use bae_gpui_app_host::{
    component_window,
    folder_fixtures::{Reads, FIRST, SECOND},
    import_fixtures::request,
};
use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeError, BridgeMetadataPresentation};
use bae_gpui_work_budgets::{
    import_command_answer, import_selection_show_refused_folder,
    import_selection_show_refused_folders, WorkBudget,
};
use gpui::TestAppContext;

use super::{
    gpui_import_window_tests::combined_draft, import_pane_lookup_tests::key,
    import_pane_lookup_tests_cover::choose_the_back_cover, section_stage::SectionStage,
};

const FIELD: &str = "set_candidate_edit_field";
const RUN: &str = "run_selection_action";
const CLEAR: &str = "clear_candidate_metadata";
const COMBINE: &str = "combine_selection";
const SEPARATE: &str = "separate_selection";
const SET_COVER: &str = "set_candidate_cover";

/// What the field's own alert says of its refused write.
const FIELD_REFUSED: &str = "Could not save that change: Something went wrong with your settings.";
const EACH_REFUSED: &str = "bae could not save a change in each of the selected folders, so it \
                            did not continue. Select a folder by itself to check it.";
const COVER_REFUSED: &str = "Could not change the cover: Something went wrong with your settings.";
const ONE_REFUSED: &str = "bae could not save a change in one of the selected folders, so it did \
                           not change the metadata of any of them.";

/// Types into the album title the pane shows, while core owes the answer to each title it is
/// sent.
fn type_over_title(stage: &mut SectionStage) {
    stage.app.host.line.hold(FIELD);
    type_into_title(stage);
}

/// Types into the album title the pane shows.
fn type_into_title(stage: &mut SectionStage) {
    stage.window.click("album-title");
    stage.settle();
    stage.window.visual.simulate_input("2");
}

/// Return, which sends the title typed into.
fn press_return(stage: &mut SectionStage) {
    stage.window.visual.simulate_keystrokes("enter");
    stage.settle();
}

/// Has the pane of the folder at `key` show its draft, and [`type_over_title`].
fn type_title(stage: &mut SectionStage, key: &[u8]) {
    stage.select(&[key]);
    stage.answer(Reads::draft(key, "Northern Sound", BridgeMetadataPresentation::Draft));
    type_over_title(stage);
}

/// [`type_title`], with Return, which sends the title.
fn send_title(stage: &mut SectionStage, key: &[u8]) {
    type_title(stage, key);
    press_return(stage);
}

/// Core answers the call of `name` that it owes the answer of.
fn answer(stage: &mut SectionStage, name: &str) {
    stage.app.host.line.release(name);
    stage.settle();
}

fn refuse_title(stage: &SectionStage) {
    stage.app.host.line.refuse_next(FIELD, BridgeError::config("The disk is full"));
}

/// Core refuses the title it owes the answer of.
fn answer_refused(stage: &mut SectionStage) {
    refuse_title(stage);
    answer(stage, FIELD);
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

/// Picks *Clear metadata* in the pane of the one folder it shows, and confirms.
fn clear_from_the_pane(stage: &mut SectionStage) {
    stage.window.click("release-editor-identify-metadata");
    stage.settle();
    stage.window.click("menu-line-1");
    stage.settle();
    stage.click("Confirm", "alert-answer-0", 1);
}

fn both_keys() -> Vec<Vec<u8>> {
    vec![FIRST.to_vec(), SECOND.to_vec()]
}

#[gpui::test]
async fn a_refused_change_shows_its_folder(_cx: &mut TestAppContext) {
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
async fn refused_changes_to_two_folders_show_both(_cx: &mut TestAppContext) {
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
async fn a_stopped_selection_command_says_so(_cx: &mut TestAppContext) {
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
    clear_from_the_pane(&mut stage);
    assert_eq!(stage.calls(CLEAR), Vec::<String>::new());
    stage.select(&[FIRST, SECOND]);

    stage.window.click("bulk-cancel");
    stage.settle();

    assert_eq!(stage.calls(CLEAR), [key()]);
    stage.app.host.line.release(RUN);
    stage.finish();
}

#[gpui::test]
async fn a_cancelled_skip_leaves_the_selection(_cx: &mut TestAppContext) {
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

/// Picks `action` from the menu of the row of the folder at [`FIRST`] while the title of the
/// folder at [`SECOND`] has the focus, and core then refuses that title.
async fn refuses_another_folders_field_under_a_row_action(action: BridgeCandidateAction) {
    let mut stage = SectionStage::listing_first_offering(action, &[]).await;
    type_title(&mut stage, SECOND);

    stage.pick_from_the_row_menu();
    stage.counted(import_command_answer("core refuses the row command's field"), answer_refused);

    assert_eq!(stage.calls(FIELD).len(), 1);
    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}

mod a_refused_field_stops_another_folders_command {
    use super::*;

    #[gpui::test]
    async fn skip(_cx: &mut TestAppContext) {
        refuses_another_folders_field_under_a_row_action(BridgeCandidateAction::Skip).await;
    }

    #[gpui::test]
    async fn import(_cx: &mut TestAppContext) {
        refuses_another_folders_field_under_a_row_action(BridgeCandidateAction::Import).await;
    }
}

/// Has core refuse the title of the folder at [`FIRST`], which the pane shows, and then has
/// `press` pick a command over that folder, which sends the title the field still shows. The
/// folder at [`SECOND`] is shown when core refuses that too.
fn refuse_the_shown_title_twice(stage: &mut SectionStage, press: fn(&mut SectionStage)) {
    type_over_title(stage);
    press_return(stage);
    answer_refused(stage);
    assert_errors(stage, &[FIELD_REFUSED]);
    stage.app.host.line.hold(FIELD);
    press(stage);
    stage.select(&[SECOND]);
    stage.answer(Reads::draft(SECOND, "Northern Sound", BridgeMetadataPresentation::Draft));

    stage.counted(import_selection_show_refused_folder(), answer_refused);

    assert_eq!(stage.calls(FIELD).len(), 2);
    assert_eq!(selected(stage), [FIRST.to_vec()]);
    assert_errors(stage, &[FIELD_REFUSED]);
}

mod a_refused_field_shows_the_commands_folder {
    use super::*;

    #[gpui::test]
    async fn skip(_cx: &mut TestAppContext) {
        let mut stage =
            SectionStage::listing_first_offering(BridgeCandidateAction::Skip, &[]).await;
        stage.select(&[FIRST]);
        stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));

        refuse_the_shown_title_twice(&mut stage, SectionStage::pick_from_the_row_menu);

        assert_eq!(stage.calls(RUN), Vec::<String>::new());
        stage.finish();
    }

    #[gpui::test]
    async fn keep_as_separate_releases(_cx: &mut TestAppContext) {
        let mut stage = SectionStage::open().await;
        stage.select(&[FIRST]);
        stage.answer(combined_draft());

        refuse_the_shown_title_twice(&mut stage, |stage| {
            stage.click("Keep as separate releases", "import-combined-separate", 0);
        });

        assert_eq!(stage.calls(SEPARATE), Vec::<String>::new());
        stage.finish();
    }
}

#[gpui::test]
async fn an_import_after_a_stopped_list_command_sends_nothing(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::listing_first(&[]).await;
    type_title(&mut stage, SECOND);
    stage.confirm_from_the_row_menu();
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.click("Import", "release-editor-identify-import", 0);

    answer_refused(&mut stage);

    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn an_import_of_the_other_folder_sends_nothing_behind_a_stopped_clear(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::ClearMetadata]).await;
    send_title(&mut stage, FIRST);
    stage.select(&[FIRST, SECOND]);
    clear_both(&mut stage);
    stage.select(&[SECOND]);
    stage.answer(Reads::draft(SECOND, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.click("Import", "release-editor-identify-import", 0);

    stage.counted(import_selection_show_refused_folder(), answer_refused);

    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    assert_errors(&mut stage, &[FIELD_REFUSED, ONE_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn a_selection_import_waits_for_a_later_change(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Import]).await;
    send_title(&mut stage, FIRST);
    stage.select(&[FIRST, SECOND]);
    stage.click("Import", "bulk-import", 1);
    send_title(&mut stage, FIRST);

    stage.app.host.line.release(FIELD);
    stage.app.cx.run_until_parked();
    assert!(stage.app.host.line.hand_on_next(), "core owes the first title's answer");
    stage.app.cx.run_until_parked();
    assert_eq!(stage.calls(FIELD).len(), 2);
    assert_eq!(stage.calls(RUN), Vec::<String>::new());
    stage.counted(import_command_answer("core answers the last title"), SectionStage::settle);

    let import = (request(), BridgeCandidateAction::Import, both_keys());
    assert_eq!(stage.calls(RUN), [format!("{import:?}")]);
    stage.finish();
}

#[gpui::test]
async fn combine_takes_the_rows_selected_at_the_press(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Combine]).await;
    send_title(&mut stage, FIRST);
    stage.select(&[FIRST, SECOND]);
    stage.app.host.line.hold(COMBINE);
    stage.click("Combine as one release", "bulk-combine", 1);
    stage.select(&[SECOND]);

    answer(&mut stage, FIELD);
    assert_eq!(stage.calls(COMBINE), [format!("{:?}", (request(), both_keys()))]);
    stage.counted(import_command_answer("core combines the folders"), |stage| {
        answer(stage, COMBINE)
    });

    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_second_press_of_combine_starts_no_run(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Combine]).await;
    stage.select(&[FIRST, SECOND]);
    stage.app.host.line.hold(COMBINE);
    stage.click("Combine as one release", "bulk-combine", 1);

    stage.click("Combine as one release while core combines", "bulk-combine", 0);

    assert_eq!(stage.calls(COMBINE), [format!("{:?}", (request(), both_keys()))]);
    assert!(stage.shows("bulk-cancel"));
    stage.counted(import_command_answer("core combines the folders"), |stage| {
        answer(stage, COMBINE)
    });
    assert_eq!(selected(&stage), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn cancel_ends_a_combine(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Combine]).await;
    stage.select(&[FIRST, SECOND]);
    stage.app.host.line.hold(COMBINE);
    stage.click("Combine as one release", "bulk-combine", 1);
    assert_eq!(stage.calls(COMBINE).len(), 1);

    stage.click("Cancel the combination", "bulk-cancel", 1);
    stage.app.host.line.release(COMBINE);

    assert!(!stage.app.host.line.hand_on(COMBINE), "*Cancel* left the combination waiting");
    stage.settle();
    assert!(!stage.shows("bulk-cancel"));
    assert_eq!(selected(&stage), both_keys());
    assert_eq!(stage.error(), None);
    stage.finish();
}

#[gpui::test]
async fn separate_takes_the_release_selected_at_the_press(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(combined_draft());
    type_over_title(&mut stage);
    press_return(&mut stage);
    stage.app.host.line.hold(SEPARATE);
    stage.click("Keep as separate releases", "import-combined-separate", 1);
    stage.select(&[SECOND]);

    answer(&mut stage, FIELD);
    assert_eq!(stage.calls(SEPARATE), [format!("{:?}", (request(), vec![FIRST.to_vec()]))]);
    stage.counted(import_command_answer("core separates the release"), |stage| {
        answer(stage, SEPARATE)
    });

    assert_eq!(selected(&stage), both_keys());
    assert!(stage.shows("bulk-card"), "the releases it made are selected");
    stage.finish();
}

#[gpui::test]
async fn a_row_action_ignores_another_folders_write(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::listing_first_offering(BridgeCandidateAction::Skip, &[]).await;
    stage.select(&[SECOND]);
    stage.answer(Reads::draft(SECOND, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(CLEAR);
    clear_from_the_pane(&mut stage);
    assert_eq!(stage.calls(CLEAR).len(), 1);

    stage.pick_from_the_row_menu();

    let skip = (request(), BridgeCandidateAction::Skip, vec![FIRST.to_vec()]);
    assert_eq!(stage.calls(RUN), [format!("{skip:?}")]);
    assert!(stage.app.host.line.is_held(CLEAR), "core still owes the clear's answer");
    stage.counted(import_command_answer("core answers the other folder's clear"), |stage| {
        answer(stage, CLEAR)
    });
    stage.finish();
}

/// Drags the folder's picture onto the cover of its pane.
fn drop_a_cover(stage: &mut SectionStage) {
    let taking = WorkBudget::discrete("Drag the picture to the cover")
        .allow_draws(3, "GPUI draws the press, the drag and its preview");
    stage.counted(taking, |stage| {
        let tile = "import-image-button-cover.jpg";
        component_window::drag_to_the_cover(&mut stage.window.visual, tile);
    });
    let dropping = WorkBudget::discrete("Drop the picture")
        .allow_draws(3, "GPUI draws the move, the release and core's answer");
    stage.counted(dropping, |stage| component_window::drop_on_the_cover(&mut stage.window.visual));
}

/// The section of the folder at [`FIRST`] with a *Clear metadata* that `clear` picks while core
/// owes the answer of a cover dropped before it, which core then refuses.
async fn refused_a_cover_before(clear: fn(&mut SectionStage)) -> SectionStage {
    let mut stage = SectionStage::listing_first(&[]).await;
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(SET_COVER);
    drop_a_cover(&mut stage);
    assert_eq!(stage.calls(SET_COVER).len(), 1);
    clear(&mut stage);
    stage.app.host.line.refuse_next(SET_COVER, BridgeError::config("The disk is full"));
    stage
        .counted(import_command_answer("core refuses the cover"), |stage| answer(stage, SET_COVER));
    assert_errors(&mut stage, &[COVER_REFUSED]);
    stage
}

mod a_clear_behind_a_refused_cover_sends_nothing {
    use super::*;

    #[gpui::test]
    async fn from_the_pane(_cx: &mut TestAppContext) {
        let stage = refused_a_cover_before(clear_from_the_pane).await;

        assert_eq!(stage.calls(CLEAR), Vec::<String>::new());
        stage.finish();
    }

    #[gpui::test]
    async fn from_the_list_row(_cx: &mut TestAppContext) {
        let stage = refused_a_cover_before(SectionStage::confirm_from_the_row_menu).await;

        assert_eq!(stage.calls(RUN), Vec::<String>::new());
        assert_eq!(selected(&stage), [FIRST.to_vec()]);
        stage.finish();
    }
}

/// The section of the folder at [`FIRST`] with a *Clear metadata* that `clear` picks, whose
/// call `owed` core has yet to answer.
async fn owing_a_clear(clear: fn(&mut SectionStage), owed: &str) -> SectionStage {
    let mut stage = SectionStage::listing_first(&[]).await;
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(owed);
    clear(&mut stage);
    assert_eq!(stage.calls(owed).len(), 1);
    stage
}

mod a_cover_dropped_after_a_clear_goes_after_it {
    use super::*;

    async fn check(clear: fn(&mut SectionStage), owed: &str) {
        let mut stage = owing_a_clear(clear, owed).await;
        drop_a_cover(&mut stage);
        assert_eq!(stage.calls(SET_COVER), Vec::<String>::new());

        stage.counted(import_command_answer("core answers the clear"), |stage| answer(stage, owed));

        assert_eq!(stage.calls(SET_COVER).len(), 1);
        assert_errors(&mut stage, &[]);
        stage.finish();
    }

    #[gpui::test]
    async fn from_the_pane(_cx: &mut TestAppContext) {
        check(clear_from_the_pane, CLEAR).await;
    }

    #[gpui::test]
    async fn from_the_list_row(_cx: &mut TestAppContext) {
        check(SectionStage::confirm_from_the_row_menu, RUN).await;
    }
}

#[gpui::test]
async fn a_cover_picked_after_a_clear_goes_after_it(_cx: &mut TestAppContext) {
    let mut stage = owing_a_clear(clear_from_the_pane, CLEAR).await;
    choose_the_back_cover(&mut stage);
    stage.window.click("cover-use");
    stage.settle();
    assert_eq!(stage.calls(SET_COVER), Vec::<String>::new());
    assert!(stage.shows("cover-done"), "the sheet waits for its save");

    stage.counted(import_command_answer("core answers the clear"), |stage| answer(stage, CLEAR));

    assert_eq!(stage.calls(SET_COVER).len(), 1);
    assert!(!stage.shows("cover-done"), "the sheet closes on the new cover");
    stage.finish();
}

#[gpui::test]
async fn a_cover_goes_when_core_refuses_the_clear_before_it(_cx: &mut TestAppContext) {
    let mut stage = owing_a_clear(clear_from_the_pane, CLEAR).await;
    drop_a_cover(&mut stage);
    assert_eq!(stage.calls(SET_COVER), Vec::<String>::new());
    stage.app.host.line.refuse_next(CLEAR, BridgeError::config("The disk is full"));

    stage.counted(import_command_answer("core refuses the clear"), |stage| answer(stage, CLEAR));

    assert_eq!(stage.calls(SET_COVER).len(), 1);
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    stage.finish();
}

#[gpui::test]
async fn a_change_refused_after_a_skip_does_not_stop_it(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::offering_both(&[BridgeCandidateAction::Skip]).await;
    stage.select(&[SECOND]);
    stage.answer(Reads::draft(SECOND, "Northern Sound", BridgeMetadataPresentation::Draft));
    stage.app.host.line.hold(CLEAR);
    clear_from_the_pane(&mut stage);
    stage.select(&[FIRST, SECOND]);
    stage.click("Skip", "bulk-skip", 1);
    stage.select(&[FIRST]);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
    refuse_title(&stage);
    type_into_title(&mut stage);
    press_return(&mut stage);
    assert_errors(&mut stage, &[FIELD_REFUSED]);
    assert_eq!(stage.calls(RUN), Vec::<String>::new());

    stage.counted(import_command_answer("core answers the clear"), |stage| answer(stage, CLEAR));

    assert_eq!(stage.calls(RUN).len(), 1);
    assert_errors(&mut stage, &[]);
    stage.finish();
}
