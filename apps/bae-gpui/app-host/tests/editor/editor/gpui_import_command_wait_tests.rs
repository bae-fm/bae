//! Import pressed in a found folder's pane while core owes the answer to a command that replaces
//! the draft, a pick from Find online included, and the changes made while that import waits.

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCatalogApplyStep, BridgeCoverFetch, BridgeMetadataPresentation,
    BridgeNeedsYouReason, BridgePaneOutcome, BridgeReleaseRecord,
};
use bae_gpui_components::ProgressStep;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{
    gpui_import_folder_tests::{
        answer_album_artists, drop_on_the_cover, over, searching, sheet_sides, take_the_picture,
        unreadable,
    },
    gpui_import_write_wait_tests::{
        answer_owed_write, bind_the_sheet, change_the_album_title, import_while_owed,
        over_an_unbound_sheet, place_the_sheet, type_an_album_title, with_reason, NOT_SAVED,
    },
    import_folder_stage::{FolderStage, Reads, FIRST},
};
use bae_gpui_app_host::credit_fixtures::picked;

use crate::test_strings::strings_in;

const UNLINK: &str = "unlink_candidate_release";
const CLEAR: &str = "clear_candidate_metadata";
const RESET: &str = "read_candidate_file_tags";

/// The pane over a draft linked to a catalog record, which Unlink clears.
pub(super) async fn linked() -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.summary.as_mut().expect("a draft has a summary").records = Some(vec![record()]);
    stage.answer(reads);
    stage
}

/// A catalog record a draft is linked to.
fn record() -> BridgeReleaseRecord {
    BridgeReleaseRecord {
        catalog: BridgeCatalog::MusicBrainz,
        url: "https://example.com/release".parse().expect("a valid address"),
    }
}

pub(super) fn unlink(stage: &mut FolderStage) {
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

pub(super) fn clear(stage: &mut FolderStage) {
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
    assert_eq!(*stage.errors.borrow(), [with_reason(NOT_SAVED)]);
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
const PEOPLE: &str = "edit_candidate_album_people";
const NOT_LOADED: &str = "Failed to load release details";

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
async fn clearing_with_a_field_that_is_not_stored_sends_nothing(_cx: &mut TestAppContext) {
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

const PICK: &str = "select_candidate_release";
const KEEP: &str = "keep_candidate_draft";

/// Goes back from Find online to the draft, whose Import the person can press.
fn back(stage: &mut FolderStage) {
    let budget = WorkBudget::discrete("Back to the draft")
        .allow_draws(3, "GPUI draws the press, the release and the draft's return");
    stage.window.counted(budget, |input| input.click("find-online-back"));
}

fn pick_and_go_back(stage: &mut FolderStage) {
    stage.pick_a_pressing();
    back(stage);
}

#[gpui::test]
async fn an_import_waits_for_a_picked_pressing(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    import_while_owed(&mut stage, PICK, pick_and_go_back);

    answer_owed_write(&mut stage, PICK);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_refused_pick_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(unreadable()));
    import_while_owed(&mut stage, PICK, pick_and_go_back);

    answer_owed_write(&mut stage, PICK);

    // The person left the row that states why, so an alert says it.
    assert!(stage.imported.borrow().is_empty());
    assert_eq!(*stage.errors.borrow(), [with_reason(NOT_LOADED)]);
    stage.finish();
}

#[gpui::test]
async fn a_pick_failing_off_its_list_says_why(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(unreadable()));
    stage.window.app.host.line.hold(PICK);
    pick_and_go_back(&mut stage);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.summary.as_mut().expect("a draft has a summary").records = Some(vec![record()]);
    stage.answer(reads);
    unlink(&mut stage);

    answer_owed_write(&mut stage, PICK);

    assert!(stage.calls(UNLINK).is_empty());
    assert_eq!(*stage.errors.borrow(), [with_reason(NOT_LOADED)]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_the_pick_that_replaced_a_refused_one(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    // The first pick's refusal, which the newer pick leaves nobody waiting for.
    stage.importer.outcomes.lock().unwrap().push_back(Err(unreadable()));
    stage.window.app.host.line.hold(PICK);
    stage.pick_a_pressing();
    stage
        .window
        .input("Pick another pressing", |input| input.click("pressing:MusicBrainz:hr-1043-mb"));
    back(&mut stage);
    stage.window.input("Import", |input| input.click("release-editor-identify-import"));
    assert_eq!(stage.calls(PICK).len(), 1);
    assert!(stage.imported.borrow().is_empty());

    answer_owed_write(&mut stage, PICK);

    assert_eq!(stage.calls(PICK).len(), 2);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// Picks a pressing, presses Import on the draft, and picks another pressing while core still
/// owes the first.
fn pick_import_and_pick_another(stage: &mut FolderStage) {
    stage.window.app.host.line.hold(PICK);
    pick_and_go_back(stage);
    stage.window.input("Import", |input| input.click("release-editor-identify-import"));
    find_release(stage);
    pick_another_pressing(stage);
    // The newer pick waits for core to answer the first.
    assert_eq!(stage.calls(PICK).len(), 1);
    assert!(stage.imported.borrow().is_empty());
}

#[gpui::test]
async fn an_import_follows_a_pick_made_while_it_waits(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    pick_import_and_pick_another(&mut stage);

    answer_owed_write(&mut stage, PICK);

    assert_eq!(stage.calls(PICK).len(), 2);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_pick_that_core_then_refuses(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    let outcomes = [Ok(BridgePaneOutcome::Done), Err(unreadable())];
    stage.importer.outcomes.lock().unwrap().extend(outcomes);
    pick_import_and_pick_another(&mut stage);

    answer_owed_write(&mut stage, PICK);

    assert!(stage.imported.borrow().is_empty());
    stage.finish();
}

/// Presses Import while core owes a field's write, then makes `change`, whose write `name`
/// waits for the field's.
fn import_and_make(stage: &mut FolderStage, name: &str, change: fn(&mut FolderStage)) {
    import_while_owed(stage, FIELD, change_the_album_title);
    change(stage);
    assert!(stage.calls(name).is_empty());
}

/// Core answers the field's write and then `name`'s, each of which the import waits for.
fn answer_the_field_and_then(stage: &mut FolderStage, name: &str) {
    answer_owed_write(stage, FIELD);
    assert_eq!(stage.calls(name).len(), 1);
    assert!(stage.imported.borrow().is_empty());
    answer_owed_write(stage, name);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
}

mod an_import_waits_for_a_later_change {
    use super::*;

    #[gpui::test]
    async fn clear_metadata(_cx: &mut TestAppContext) {
        let mut stage = FolderStage::showing_a_draft().await;
        stage.window.app.host.line.hold(CLEAR);
        import_and_make(&mut stage, CLEAR, clear);

        answer_the_field_and_then(&mut stage, CLEAR);

        stage.finish();
    }

    #[gpui::test]
    async fn the_unlink(_cx: &mut TestAppContext) {
        let mut stage = linked().await;
        stage.window.app.host.line.hold(UNLINK);
        import_and_make(&mut stage, UNLINK, unlink);

        answer_the_field_and_then(&mut stage, UNLINK);

        stage.finish();
    }

    #[gpui::test]
    async fn sheet_audio(_cx: &mut TestAppContext) {
        let mut stage = over_an_unbound_sheet().await;
        stage.window.app.host.line.hold("set_sheet_binding");
        import_and_make(&mut stage, "set_sheet_binding", bind_the_sheet);

        answer_the_field_and_then(&mut stage, "set_sheet_binding");

        stage.finish();
    }

    #[gpui::test]
    async fn unsent_title(_cx: &mut TestAppContext) {
        let mut stage = over(sheet_sides()).await;
        stage.window.app.host.line.hold(FIELD);
        import_while_owed(&mut stage, "set_sheet_place", place_the_sheet);
        change_the_album_title(&mut stage);
        assert!(stage.calls(FIELD).is_empty());

        answer_owed_write(&mut stage, "set_sheet_place");
        assert_eq!(stage.calls(FIELD).len(), 1);
        assert!(stage.imported.borrow().is_empty());
        answer_owed_write(&mut stage, FIELD);

        assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
        stage.finish();
    }

    #[gpui::test]
    async fn typed_title(_cx: &mut TestAppContext) {
        let mut stage = searching().await;
        import_and_type_a_title(&mut stage);

        answer_owed_write(&mut stage, PICK);
        assert_eq!(stage.calls(FIELD).len(), 1);
        assert!(stage.imported.borrow().is_empty());
        answer_owed_write(&mut stage, FIELD);

        assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
        stage.finish();
    }
}

mod an_import_after_a_refused_later_change_sends_nothing {
    use super::*;

    #[gpui::test]
    async fn clear_metadata(_cx: &mut TestAppContext) {
        let mut stage = FolderStage::showing_a_draft().await;
        stage.window.app.host.line.refuse_next(CLEAR, unreadable());
        import_and_make(&mut stage, CLEAR, clear);

        answer_owed_write(&mut stage, FIELD);

        assert_eq!(stage.calls(CLEAR).len(), 1);
        assert!(stage.imported.borrow().is_empty());
        assert_eq!(*stage.errors.borrow(), [with_reason(NOT_SAVED)]);
        stage.finish();
    }

    #[gpui::test]
    async fn typed_title(_cx: &mut TestAppContext) {
        let mut stage = searching().await;
        stage.window.app.host.line.refuse_next(FIELD, unreadable());
        import_and_type_a_title(&mut stage);

        answer_owed_write(&mut stage, PICK);
        answer_owed_write(&mut stage, FIELD);

        assert!(stage.imported.borrow().is_empty());
        assert_eq!(*stage.errors.borrow(), [with_reason(NOT_SAVED)]);
        stage.finish();
    }
}

/// Presses Import while core owes a pick's answer, then types a title and sends it with Return.
fn import_and_type_a_title(stage: &mut FolderStage) {
    stage.window.app.host.line.hold(FIELD);
    import_while_owed(stage, PICK, pick_and_go_back);
    type_an_album_title(stage);
}

/// Removes the album's first credit in its picker.
fn remove_the_first_credit(stage: &mut FolderStage) {
    stage.window.input("Open the album's artists", |input| input.click("album-artist-field"));
    stage.window.input("Remove the first credit", |input| input.click("people-credit-0-remove"));
}

#[gpui::test]
async fn an_import_stops_at_a_refused_credit_removal(_cx: &mut TestAppContext) {
    // With no track rows, the release's artist field is the pane's one.
    let mut stage = over(Vec::new()).await;
    answer_album_artists(&mut stage, &[picked("Mara Quill"), picked("Juno Vale")]);
    stage.window.app.host.line.refuse_next(PEOPLE, unreadable());
    import_while_owed(&mut stage, PEOPLE, remove_the_first_credit);

    answer_owed_write(&mut stage, PEOPLE);

    assert!(stage.imported.borrow().is_empty());
    assert_eq!(*stage.errors.borrow(), [with_reason(NOT_SAVED)]);
    stage.finish();
}

/// The covers have their own queue, which has no write when Import is pressed.
#[gpui::test]
async fn the_wait_lasts_for_a_change_made_meanwhile(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold("set_candidate_cover");
    import_while_owed(&mut stage, FIELD, change_the_album_title);
    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);

    answer_owed_write(&mut stage, FIELD);
    assert_eq!(stage.calls("set_candidate_cover").len(), 1);
    assert!(stage.imported.borrow().is_empty());
    answer_owed_write(&mut stage, "set_candidate_cover");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// The pane on Find online for a folder that waits on the person, who can keep its own draft.
async fn needing_an_answer() -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let presentation = BridgeMetadataPresentation::FindOnline;
    let mut reads = Reads::draft(FIRST, "Northern Sound", presentation);
    reads.head.live.needs_you = Some(BridgeNeedsYouReason::Matches { count: 2 });
    stage.answer(reads);
    stage
}

fn keep_own_draft(stage: &mut FolderStage) {
    stage.window.input("Keep own draft", |input| input.click("find-online-keep-own-draft"));
    back(stage);
}

#[gpui::test]
async fn a_refused_kept_draft_stops_the_import(_cx: &mut TestAppContext) {
    let mut stage = needing_an_answer().await;
    stage.window.app.host.line.refuse_next(KEEP, unreadable());
    import_while_owed(&mut stage, KEEP, keep_own_draft);

    answer_owed_write(&mut stage, KEEP);

    assert!(stage.imported.borrow().is_empty());
    assert_eq!(*stage.errors.borrow(), [unreadable().to_string()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_kept_draft(_cx: &mut TestAppContext) {
    let mut stage = needing_an_answer().await;
    import_while_owed(&mut stage, KEEP, keep_own_draft);

    answer_owed_write(&mut stage, KEEP);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

/// Opens the Change cover sheet of a draft linked to no catalog, and goes to Find online from it.
fn find_release(stage: &mut FolderStage) {
    stage.open_cover_sheet(BridgeCoverFetch::Unlinked);
    stage.open_find_online("Find release", "cover-find-release");
}

#[gpui::test]
async fn a_pick_made_while_a_reset_is_owed_goes_after_it(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold(RESET);
    reset(&mut stage);
    find_release(&mut stage);

    stage.pick_a_pressing();
    assert!(stage.calls(PICK).is_empty(), "core has not answered the reset");
    answer_owed_write(&mut stage, RESET);

    assert_eq!(stage.calls(PICK).len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_newer_pick_goes_after_the_older_one_core_refuses(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(unreadable()));
    let line = stage.window.app.host.line.clone();
    line.hold(PICK);
    stage.pick_a_pressing();
    pick_another_pressing(&mut stage);
    assert_eq!(stage.calls(PICK).len(), 1, "core has not answered the first pick");

    stage.window.app.counted(WorkBudget::discrete("Core refuses the first pick"), |_| {
        // Core answers the first pick and owes the answer to the one after it.
        line.release(PICK);
        line.hand_on(PICK);
        line.hold(PICK);
    });

    assert_eq!(stage.calls(PICK).len(), 2);
    assert_the_newer_pick_loads(&mut stage, "pressing:MusicBrainz:hr-1042-mb-retry-button");
    answer_owed_write(&mut stage, PICK);
    stage.finish();
}

fn pick_another_pressing(stage: &mut FolderStage) {
    stage
        .window
        .input("Pick another pressing", |input| input.click("pressing:MusicBrainz:hr-1043-mb"));
}

/// The row of the pick made last names the step of its read, and the row of the pick before it,
/// whose Retry button is `older_retry`, states no failure.
fn assert_the_newer_pick_loads(stage: &mut FolderStage, older_retry: &'static str) {
    let step = BridgeCatalogApplyStep::ReadingRelease { catalog: BridgeCatalog::MusicBrainz };
    let importer = stage.importer.clone();
    stage.window.app.counted(WorkBudget::discrete("The read names its step"), |_| {
        importer.owe_step(Some(step));
    });
    let words = ProgressStep::catalog(step).label.text(&strings_in("en-US"));
    assert_eq!(stage.window.times_painted(&words), 1, "the newer pick's row loads");
    assert!(!stage.window.shows(older_retry));
    assert!(stage.errors.borrow().is_empty());
}

/// The shown folder's head arrives with other audio files, which cancels the folder's pick.
fn change_the_audio(stage: &mut FolderStage) {
    let mut head =
        Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::FindOnline).head;
    head.candidate.file_metadata_identity = "other-audio".into();
    stage.window.app.counted(WorkBudget::discrete("The folder's audio changes"), |_| {
        stage.candidates.head.answer(FIRST.to_vec(), Some(head));
    });
}

#[gpui::test]
async fn a_pick_after_the_audio_changed_does_not_wait_for_the_cancelled_one(
    _cx: &mut TestAppContext,
) {
    let mut stage = searching().await;
    stage.window.app.host.line.hold(PICK);
    stage.pick_a_pressing();

    change_the_audio(&mut stage);
    pick_another_pressing(&mut stage);

    assert_eq!(stage.calls(PICK).len(), 2, "core still owes the cancelled pick's answer");
    assert_the_newer_pick_loads(&mut stage, "pressing:MusicBrainz:hr-1042-mb-retry-button");
    back(&mut stage);
    stage.window.input("Import", |input| input.click("release-editor-identify-import"));
    assert!(stage.imported.borrow().is_empty(), "core has not answered the newer pick");
    answer_owed_write(&mut stage, PICK);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn a_pick_does_not_wait_for_the_picks_cancelled_before_it(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.window.app.host.line.hold(PICK);
    stage.pick_a_pressing();
    pick_another_pressing(&mut stage);
    assert_eq!(stage.calls(PICK).len(), 1, "core has not answered the first pick");

    change_the_audio(&mut stage);
    stage.pick_a_pressing();

    assert_eq!(stage.calls(PICK).len(), 2, "core still owes the first pick's answer");
    assert_the_newer_pick_loads(&mut stage, "pressing:MusicBrainz:hr-1043-mb-retry-button");
    answer_owed_write(&mut stage, PICK);
    stage.finish();
}

#[gpui::test]
async fn an_import_goes_on_when_the_audio_change_cancels_its_pick(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    import_while_owed(&mut stage, PICK, pick_and_go_back);

    change_the_audio(&mut stage);

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    assert!(stage.errors.borrow().is_empty());
    answer_owed_write(&mut stage, PICK);
    stage.finish();
}

#[gpui::test]
async fn a_pick_goes_after_the_field(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.host.line.hold(FIELD);
    change_the_album_title(&mut stage);
    find_release(&mut stage);

    stage.pick_a_pressing();
    assert!(stage.calls(PICK).is_empty(), "the field is stored first");
    answer_owed_write(&mut stage, FIELD);

    assert_eq!(stage.calls(PICK).len(), 1);
    stage.finish();
}
