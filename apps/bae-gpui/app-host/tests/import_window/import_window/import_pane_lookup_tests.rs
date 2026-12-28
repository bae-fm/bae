//! The lookups a person makes in a folder's pane, through the whole section: *Automatic*, the
//! typed search, a pressing, a field and *Import*.

use std::{collections::VecDeque, sync::Arc};

use bae_gpui_app_host::{
    folder_fixtures::{owe_identify, Reads, FIRST},
    import_fixtures::{candidate_head, candidate_summary},
};
use bae_gpui_bae_kit::{
    bridge_labels_after, BridgeCandidateDraftSummary, BridgeCandidateImportStatus, BridgeError,
    BridgeImportPhase, BridgeImportStep, BridgeLabelChange, BridgeLabelRow, BridgeListPlace,
    BridgeMetadataPresentation, BridgePrepareStep, BridgeRawLabelEdit, BridgeSearchCards,
    BridgeSearchHead, BridgeSearchQuery, BridgeSearchSources, BridgeSearchStatus,
    BridgeTypedSearchHead,
};
use bae_gpui_components::CommittedTextField;
use bae_gpui_fake_core::{FakeImportCandidateQueries, OwedAnswers};
use bae_gpui_fixtures::pressings;
use bae_gpui_work_budgets::{
    import_command_answer, import_pane_commit_field, import_pane_identify,
    import_pane_leave_moved_label, import_pane_pick, import_pane_remove_typed_label,
    import_pane_search, import_pane_start_import, import_pane_step, import_split_drag,
};
use gpui::{point, px, Modifiers, MouseButton, TestAppContext};

use super::section_stage::SectionStage;

const PRESSING: &str = "pressing:MusicBrainz:hr-1042-mb";

pub(super) fn key() -> String {
    format!("{:?}", FIRST.to_vec())
}

/// Opens the typed search from the pane, and answers what Find online reads as it opens.
fn open_search(stage: &mut SectionStage) {
    stage.window.click("release-editor-identify-search");
    stage.settle();
    owe_identify(&stage.identify);
    stage.settle();
}

/// Answers the typed search for `artist` with one release of one pressing.
fn answer_search(stage: &SectionStage, artist: &str) {
    let typed = BridgeTypedSearchHead {
        query: BridgeSearchQuery::General { artist: artist.into(), album: String::new() },
        unusable_barcode: None,
        status: BridgeSearchStatus::Found,
    };
    stage.identify.owe_search_head(BridgeSearchHead {
        typed: Some(typed),
        signals: None,
        artwork_image: None,
    });
    stage.identify.owe_search_sources(BridgeSearchSources { sources: Vec::new() });
    let rows = vec![pressings::pressing(pressings::cd())];
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    stage.identify.owe_search_cards(BridgeSearchCards { groups });
}

/// Types `artist` into the search form, which each character draws once.
fn type_artist(stage: &mut SectionStage, artist: &str) {
    stage.window.click("search-artist");
    stage.settle();
    stage.window.type_text(artist);
    stage.settle();
}

#[gpui::test]
async fn identifies_automatically(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;

    let identify = stage.identify.clone();
    stage.counted(import_pane_identify(), |stage| {
        stage.window.click("release-editor-identify-automatic");
        stage.window.visual.run_until_parked();
        owe_identify(&identify);
    });

    assert_eq!(stage.calls("identify_automatically"), [key()]);
    assert!(stage.shows("find-online-back"));
    assert!(stage.shows(PRESSING));
    stage.finish();
}

#[gpui::test]
async fn search_lists_the_catalogs_releases(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    open_search(&mut stage);
    // Search opens the form and starts nothing.
    assert_eq!(stage.calls("start_candidate_search"), Vec::<String>::new());
    type_artist(&mut stage, "Harbor Kettle");

    stage.counted(import_pane_search(), |stage| {
        stage.window.shortcut("enter");
        stage.window.visual.run_until_parked();
        answer_search(stage, "Harbor Kettle");
    });

    let query = BridgeSearchQuery::General { artist: "Harbor Kettle".into(), album: String::new() };
    assert_eq!(stage.calls("start_candidate_search"), [format!("{}, {query:?}", key())]);
    assert_eq!(stage.calls("identify_automatically"), Vec::<String>::new());
    assert!(stage.shows(PRESSING));
    stage.finish();
}

#[gpui::test]
async fn picks_a_pressing(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    open_search(&mut stage);
    type_artist(&mut stage, "Harbor Kettle");
    stage.window.shortcut("enter");
    stage.settle();
    answer_search(&stage, "Harbor Kettle");
    stage.settle();

    let candidates = stage.candidates.clone();
    stage.counted(import_pane_pick(), |stage| {
        stage.window.click(PRESSING);
        stage.window.visual.run_until_parked();
        let picked = candidate_summary("Album Title One", "1987");
        candidates.summary.answer(FIRST.to_vec(), Some(picked));
    });

    assert_eq!(stage.calls("select_candidate_release").len(), 1);
    assert!(stage.calls("select_candidate_release")[0].starts_with(&key()));
    assert_eq!(stage.calls("subscribe_catalog_apply_step").len(), 1);
    assert!(stage.fills("Album Title One"));
    assert!(!stage.shows("find-online-back"), "the pane leaves the results for the draft");
    stage.finish();
}

#[gpui::test]
async fn commits_album_title(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.window.click("album-title");
    stage.settle();
    stage.window.shortcut("ctrl-a");
    stage.window.type_text("Edited Album Title");
    stage.settle();
    assert_eq!(stage.calls("set_candidate_edit_field"), Vec::<String>::new());

    let candidates = stage.candidates.clone();
    stage.counted(import_pane_commit_field(), |stage| {
        stage.window.shortcut("enter");
        stage.window.visual.run_until_parked();
        let stored = candidate_summary("Edited Album Title", "1987");
        candidates.summary.answer(FIRST.to_vec(), Some(stored));
    });

    let calls = stage.calls("set_candidate_edit_field");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].starts_with(&key()), "{calls:?}");
    assert!(
        calls[0].contains("AlbumTitle") && calls[0].contains("Edited Album Title"),
        "{calls:?}"
    );
    assert!(stage.fills("Edited Album Title"));
    stage.finish();
}

/// The head of the folder at [`FIRST`] whose import has got to `step`.
fn importing(step: BridgeImportStep) -> bae_gpui_bae_kit::BridgeImportCandidateHead {
    let mut head = candidate_head(FIRST, "audio", BridgeMetadataPresentation::Draft);
    head.candidate.source_folder_name = "Northern Sound".into();
    head.import_status = Some(BridgeCandidateImportStatus::Importing { step });
    head
}

#[gpui::test]
async fn starts_import(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    let preparing = BridgeImportStep::Preparing { step: BridgePrepareStep::ValidatingSourceFiles };

    let candidates = stage.candidates.clone();
    stage.counted(import_pane_start_import(), |stage| {
        stage.window.click("release-editor-identify-import");
        stage.window.visual.run_until_parked();
        candidates.head.answer(FIRST.to_vec(), Some(importing(preparing)));
    });
    assert_eq!(stage.calls("start_import"), [key()]);
    assert!(stage.paints("Validating source files…"));

    // A step of the import draws the window once, for the bar.
    let running = BridgeImportStep::Running { phase: BridgeImportPhase::ReadingFiles };
    let candidates = stage.candidates.clone();
    stage.counted(import_pane_step(), |_| {
        candidates.head.answer(FIRST.to_vec(), Some(importing(running)));
    });
    stage.finish();
}

/// The draft of the folder at [`FIRST`], whose pressing has `labels`.
fn labelled_draft(labels: Vec<BridgeLabelRow>) -> BridgeCandidateDraftSummary {
    let mut summary = candidate_summary("Northern Sound", "1987");
    summary.metadata_draft.pressing.labels = labels;
    summary
}

/// The section showing the draft of the folder at [`FIRST`], whose pressing has `labels`.
async fn showing_labels(labels: &[BridgeRawLabelEdit]) -> SectionStage {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.summary = Some(labelled_draft(label_rows(labels)));
    stage.answer(reads);
    stage
}

/// Presses Remove on the draft's one label and then Import, while the removal waits for core.
async fn removes_a_label_and_imports() -> SectionStage {
    let mut stage = showing_labels(&[label(1, "Label A")]).await;
    stage.app.host.line.hold("change_candidate_labels");
    stage.click("Remove a label", "remove-label-0", 0);
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls("change_candidate_labels").len(), 1);
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    stage
}

#[gpui::test]
async fn import_waits_for_a_removal(_cx: &mut TestAppContext) {
    let mut stage = removes_a_label_and_imports().await;
    let candidates = stage.candidates.clone();
    stage.app.host.line.change_on_next_write("change_candidate_labels", move || {
        candidates.summary.answer(FIRST.to_vec(), Some(labelled_draft(Vec::new())));
    });

    stage.app.host.line.release("change_candidate_labels");
    stage.settle();

    assert_eq!(stage.calls("start_import"), [key()]);
    assert!(!stage.shows("remove-label-0"));
    stage.finish();
}

#[gpui::test]
async fn an_import_stops_at_a_refused_removal(_cx: &mut TestAppContext) {
    let mut stage = removes_a_label_and_imports().await;
    let refusal = BridgeError::config("The disk is full");
    stage.app.host.line.refuse_next("change_candidate_labels", refusal);

    stage.app.host.line.release("change_candidate_labels");
    stage.settle();

    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    let refused = "Could not save that change: Something went wrong with your settings.";
    assert_eq!(stage.error().as_deref(), Some(refused));
    assert!(stage.shows("remove-label-0"));
    stage.finish();
}

fn label(number: usize, name: &str) -> BridgeRawLabelEdit {
    BridgeRawLabelEdit {
        id: format!("label-{number}"),
        name: name.into(),
        catalog_number: format!("AB {number}00"),
    }
}

fn label_rows(labels: &[BridgeRawLabelEdit]) -> Vec<BridgeLabelRow> {
    let rows = labels.iter().enumerate().map(|(index, label)| BridgeLabelRow {
        label: label.clone(),
        place: BridgeListPlace { labelled: index == 0, adds_row: index + 1 == labels.len() },
        removal_name: label.name.clone(),
    });
    rows.collect()
}

/// The section showing a draft with two labels, the second's name typed over in its field,
/// which keeps the focus.
async fn types_over_the_second_label() -> SectionStage {
    let mut stage = showing_labels(&[label(1, "Label A"), label(2, "Label B")]).await;
    type_over_label(&mut stage, "label-name-1");
    assert_eq!(stage.calls("change_candidate_labels"), Vec::<String>::new());
    stage
}

/// Types `Label New` over the name in the field `id`, which keeps the focus.
fn type_over_label(stage: &mut SectionStage, id: &'static str) {
    stage.window.click(id);
    stage.settle();
    stage.window.shortcut("ctrl-a");
    stage.window.type_text("Label New");
    stage.settle();
}

/// Has another write leave the draft with `labels`.
fn another_write_leaves(stage: &mut SectionStage, labels: &[BridgeRawLabelEdit]) {
    let summary = labelled_draft(label_rows(labels));
    stage.candidates.summary.answer(FIRST.to_vec(), Some(summary));
    stage.settle();
}

/// Core's refusal of the text typed in the second label once the draft no longer has it.
fn second_label_gone() -> BridgeError {
    let change = BridgeLabelChange::Name { id: "label-2".into(), name: "Label New".into() };
    let refused = bridge_labels_after(vec![label(1, "Label A")], vec![change]);
    refused.expect_err("the row is gone")
}

const ROW_GONE: &str =
    "Could not save that change: That row no longer exists, so bae did not save your text.";

#[gpui::test]
async fn an_import_stops_at_text_of_a_removed_label(_cx: &mut TestAppContext) {
    let mut stage = types_over_the_second_label().await;
    stage.app.host.line.hold("change_candidate_labels");
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls("change_candidate_labels").len(), 1);

    another_write_leaves(&mut stage, &[label(1, "Label A")]);
    stage.app.host.line.refuse_next("change_candidate_labels", second_label_gone());
    stage.app.host.line.release("change_candidate_labels");
    stage.settle();

    assert_eq!(stage.error().as_deref(), Some(ROW_GONE));
    assert_eq!(stage.calls("change_candidate_labels").len(), 1);
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn the_text_being_typed_in_a_removed_label_is_refused(_cx: &mut TestAppContext) {
    let mut stage = types_over_the_second_label().await;
    stage.app.host.line.refuse_next("change_candidate_labels", second_label_gone());

    stage.counted(import_pane_remove_typed_label(), |stage| {
        another_write_leaves(stage, &[label(1, "Label A")]);
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].contains(r#"Name { id: "label-2", name: "Label New" }"#), "{calls:?}");
    assert_eq!(stage.error().as_deref(), Some(ROW_GONE));
    assert!(!stage.fills("Label New"));
    stage.finish();
}

#[gpui::test]
async fn a_typed_name_stays_with_its_label(_cx: &mut TestAppContext) {
    let mut stage = types_over_the_second_label().await;

    core_stores_next(&stage, &[label(2, "Label New")]);
    stage.counted(import_pane_leave_moved_label(), |stage| {
        another_write_leaves(stage, &[label(2, "Label B")]);
        stage.window.click("album-title");
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].contains(r#"Name { id: "label-2", name: "Label New" }"#), "{calls:?}");
    assert_eq!(stage.error(), None);
    assert!(stage.fills("Label New"));
    stage.finish();
}

#[gpui::test]
async fn a_resize_of_the_split_sends_no_read(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    // The divider stands after the list's 420 points.
    let (press, calls) = (point(px(420.), px(100.)), stage.app.host.line.calls().len());
    // The pointer's first move past GPUI's threshold starts the drag.
    stage.window.visual.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    let moved = point(press.x + px(3.), press.y);
    stage.window.visual.simulate_mouse_move(moved, Some(MouseButton::Left), Modifiers::none());
    stage.settle();

    let wider = point(press.x + px(20.), press.y);
    stage.counted(import_split_drag(), |stage| {
        let visual = &mut stage.window.visual;
        visual.simulate_mouse_move(wider, Some(MouseButton::Left), Modifiers::none());
    });
    stage.window.visual.simulate_mouse_up(wider, MouseButton::Left, Modifiers::none());
    stage.settle();

    assert_eq!(stage.app.host.line.calls().len(), calls);
    stage.finish();
}

#[gpui::test]
async fn an_import_runs_after_removing_the_typed_label(_cx: &mut TestAppContext) {
    let mut stage = showing_labels(&[label(1, "Label A")]).await;
    type_over_label(&mut stage, "label-name-0");
    stage.app.host.line.hold("change_candidate_labels");
    stage.click("Remove a label", "remove-label-0", 0);
    stage.click("Import", "release-editor-identify-import", 0);

    stage.app.host.line.release("change_candidate_labels");
    stage.app.cx.run_until_parked();
    assert!(stage.app.host.line.hand_on_next(), "core owes the typed name's answer");
    stage.app.cx.run_until_parked();
    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 2);
    assert!(calls[0].contains(r#"Name { id: "label-1", name: "Label New" }"#), "{calls:?}");
    assert!(calls[1].contains(r#"Remove { id: "label-1" }"#), "{calls:?}");
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    stage.counted(import_command_answer("core answers the removal"), SectionStage::settle);

    assert_eq!(stage.calls("start_import"), [key()]);
    stage.finish();
}

/// Has core owe each label change, and presses *Add label* `times` times.
fn add_labels(stage: &mut SectionStage, times: usize) {
    stage.app.host.line.hold("change_candidate_labels");
    for _ in 0..times {
        stage.window.click("add-label");
        stage.settle();
    }
}

#[gpui::test]
async fn a_waiting_add_keeps_another_writes_removal(_cx: &mut TestAppContext) {
    let [first, second, third] = [label(1, "Label A"), label(2, "Label B"), label(3, "Label C")];
    let mut stage = showing_labels(&[first.clone(), second, third.clone()]).await;
    add_labels(&mut stage, 2);
    another_write_leaves(&mut stage, &[first, third]);

    stage.counted(import_command_answer("core answers the first add"), |stage| {
        stage.app.host.line.release("change_candidate_labels");
        stage.settle();
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 2);
    assert!(calls[1].ends_with("[Add]"), "{calls:?}");
    assert!(stage.fills("AB 300"));
    assert!(!stage.fills("AB 200"));
    stage.finish();
}

#[gpui::test]
async fn an_added_label_joins_the_labels_another_write_left(_cx: &mut TestAppContext) {
    let mut stage = showing_labels(&[label(1, "Label A")]).await;
    stage.app.host.line.hold("set_candidate_edit_field");
    stage.window.click("album-title");
    stage.settle();
    stage.window.type_text("2");
    stage.window.shortcut("enter");
    stage.settle();
    stage.window.click("add-label");
    stage.settle();
    another_write_leaves(&mut stage, &[label(9, "Label Picked")]);
    assert_eq!(stage.calls("change_candidate_labels"), Vec::<String>::new());

    stage.counted(import_command_answer("core answers the title"), |stage| {
        stage.app.host.line.release("set_candidate_edit_field");
        stage.settle();
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].ends_with("[Add]"), "{calls:?}");
    assert!(stage.fills("Label Picked"));
    assert!(!stage.fills("Label A"));
    stage.finish();
}

/// Has core store `labels` as it makes the next change of the labels.
fn core_stores_next(stage: &SectionStage, labels: &[BridgeRawLabelEdit]) {
    core_stores_in_turn(stage, &[labels]);
}

/// Has core store the next changes of the labels, each leaving the draft with the next of
/// `drafts`.
fn core_stores_in_turn(stage: &SectionStage, drafts: &[&[BridgeRawLabelEdit]]) {
    let drafts = drafts.iter().map(|labels| labelled_draft(label_rows(labels))).collect();
    store_in_turn(stage.app.host.line.clone(), stage.candidates.clone(), drafts);
}

fn store_in_turn(
    line: OwedAnswers,
    candidates: Arc<FakeImportCandidateQueries>,
    mut drafts: VecDeque<BridgeCandidateDraftSummary>,
) {
    let Some(summary) = drafts.pop_front() else { return };
    let next = line.clone();
    line.change_on_next_write("change_candidate_labels", move || {
        candidates.summary.answer(FIRST.to_vec(), Some(summary));
        store_in_turn(next, candidates, drafts);
    });
}

/// Has core refuse the next change of the labels.
fn refuse_next_label_change(stage: &SectionStage) {
    let refusal = BridgeError::config("The label cannot be stored.");
    stage.app.host.line.refuse_next("change_candidate_labels", refusal);
}

/// The section showing a draft with `labels`, where core refused `Label New` typed over the
/// first label's name, and the person has dismissed the alert that said so.
async fn showing_a_refused_label_name(labels: &[BridgeRawLabelEdit]) -> SectionStage {
    let mut stage = showing_labels(labels).await;
    type_over_label(&mut stage, "label-name-0");
    refuse_next_label_change(&stage);
    stage.window.click("album-title");
    stage.settle();
    assert!(stage.error().is_some());
    stage.dismiss_error();
    stage
}

#[gpui::test]
async fn an_import_stores_each_text_of_a_label_row(_cx: &mut TestAppContext) {
    let mut stage = showing_a_refused_label_name(&[label(1, "Label A")]).await;
    stage.window.click("label-catalog-number-0");
    stage.settle();
    stage.window.shortcut("ctrl-a");
    stage.window.type_text("CAT-NEW");
    stage.settle();

    let stored = BridgeRawLabelEdit { catalog_number: "CAT-NEW".into(), ..label(1, "Label New") };
    core_stores_next(&stage, &[stored]);
    stage.click("Import", "release-editor-identify-import", 2);

    // Import sends the focused number, and the refused name again, in either order.
    let calls = stage.calls("change_candidate_labels");
    let sent = &calls[calls.len() - 2..];
    for change in [
        r#"CatalogNumber { id: "label-1", catalog_number: "CAT-NEW" }"#,
        r#"Name { id: "label-1", name: "Label New" }"#,
    ] {
        assert!(sent.iter().any(|call| call.contains(change)), "{calls:?}");
    }
    assert_eq!(stage.calls("start_import"), [key()]);
    assert!(stage.fills("Label New"));
    assert!(stage.fills("CAT-NEW"));
    stage.finish();
}

#[gpui::test]
async fn removing_a_label_takes_its_refused_text(_cx: &mut TestAppContext) {
    let [first, second] = [label(1, "Label A"), label(2, "Label B")];
    let mut stage = showing_a_refused_label_name(&[first, second.clone()]).await;
    core_stores_next(&stage, &[second]);

    stage.click("Remove a label", "remove-label-0", 2);

    assert!(stage.fills("Label B"));
    assert!(stage.fills("AB 200"));
    assert!(!stage.fills("Label New"));
    // Nothing of the removed row is left for Import to send.
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls("start_import"), [key()]);
    assert_eq!(stage.calls("change_candidate_labels").len(), 2);
    stage.finish();
}

#[gpui::test]
async fn removing_a_label_during_a_pause_keeps_it_removed(_cx: &mut TestAppContext) {
    let [first, second] = [label(1, "Label A"), label(2, "Label B")];
    let mut stage = showing_labels(&[first.clone(), second]).await;
    type_over_label(&mut stage, "label-name-1");
    let renamed = label(2, "Label New");
    core_stores_in_turn(&stage, &[&[first, renamed.clone()], &[renamed]]);

    // The two writes' answers and the draft that core stores with them.
    stage.click("Remove a label", "remove-label-0", 3);
    stage.counted(import_command_answer("the pause in typing ends"), |stage| {
        stage.app.cx.executor().advance_clock(CommittedTextField::DELAY);
        stage.settle();
    });

    // The press moves the focus off the other row's field, which sends its name then, so the
    // end of the pause sends nothing more.
    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 2, "{calls:?}");
    for change in [r#"Remove { id: "label-1" }"#, r#"Name { id: "label-2", name: "Label New" }"#] {
        assert!(calls.iter().any(|call| call.contains(change)), "{calls:?}");
    }
    assert!(stage.fills("Label New"));
    assert!(!stage.fills("Label A"));
    stage.finish();
}

#[gpui::test]
async fn a_refused_removal_leaves_each_row_its_text(_cx: &mut TestAppContext) {
    let [first, second] = [label(1, "Label A"), label(2, "Label B")];
    let mut stage = showing_a_refused_label_name(&[first.clone(), second]).await;
    refuse_next_label_change(&stage);
    stage.click("Remove a label", "remove-label-0", 2);
    assert!(stage.error().is_some());
    stage.dismiss_error();

    // Another write to the draft removes the second label.
    stage.counted(import_command_answer("another write removes a label"), |stage| {
        another_write_leaves(stage, &[first]);
    });

    assert!(stage.fills("Label New"));
    assert!(stage.fills("AB 100"));
    assert!(!stage.fills("AB 200"));
    stage.finish();
}

#[gpui::test]
async fn a_name_sent_after_a_refused_removal_keeps_both_rows(_cx: &mut TestAppContext) {
    let [first, second] = [label(1, "Label A"), label(2, "Label B")];
    let mut stage = showing_a_refused_label_name(&[first, second]).await;
    stage.app.host.line.hold("change_candidate_labels");
    stage.click("Remove a label", "remove-label-0", 0);
    stage.window.click("label-name-1");
    stage.settle();
    stage.window.shortcut("ctrl-a");
    stage.window.type_text("Label Newer");
    stage.window.click("album-title");
    stage.settle();
    assert_eq!(stage.calls("change_candidate_labels").len(), 2);

    refuse_next_label_change(&stage);
    stage.counted(import_command_answer("core refuses the removal"), |stage| {
        stage.app.host.line.release("change_candidate_labels");
        // The removal takes its refusal before core is told what the name's write stores.
        assert!(stage.app.host.line.hand_on("change_candidate_labels"));
        stage.app.cx.run_until_parked();
        core_stores_next(stage, &[label(1, "Label A"), label(2, "Label Newer")]);
        stage.settle();
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert!(calls[2].contains(r#"Name { id: "label-2", name: "Label Newer" }"#), "{calls:?}");
    assert!(stage.error().is_some());
    assert!(stage.fills("Label New"));
    assert!(stage.fills("Label Newer"));
    stage.finish();
}

#[gpui::test]
async fn a_second_removal_keeps_a_refused_one(_cx: &mut TestAppContext) {
    let [first, second] = [label(1, "Label A"), label(2, "Label B")];
    let mut stage = showing_labels(&[first.clone(), second]).await;
    stage.app.host.line.hold("change_candidate_labels");
    stage.click("Remove a label", "remove-label-0", 0);
    stage.click("Remove another label", "remove-label-1", 0);
    assert_eq!(stage.calls("change_candidate_labels").len(), 1);

    refuse_next_label_change(&stage);
    stage.counted(import_command_answer("core refuses the first removal"), |stage| {
        stage.app.host.line.release("change_candidate_labels");
        stage.settle();
    });
    assert!(stage.error().is_some());
    stage.counted(import_command_answer("core stores the second removal"), |stage| {
        another_write_leaves(stage, &[first]);
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 2);
    assert!(calls[1].contains(r#"Remove { id: "label-2" }"#), "{calls:?}");
    assert!(stage.fills("Label A"));
    assert!(stage.fills("AB 100"));
    assert!(!stage.fills("AB 200"));
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_waiting_removal(_cx: &mut TestAppContext) {
    let [first, second] = [label(1, "Label A"), label(2, "Label B")];
    let mut stage = showing_labels(&[first, second.clone()]).await;
    stage.app.host.line.hold("change_candidate_labels");
    stage.click("Remove a label", "remove-label-0", 0);
    stage.click("Remove another label", "remove-label-1", 0);
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());

    core_stores_next(&stage, &[second]);
    let line = stage.app.host.line.clone();
    let budget = import_command_answer("core answers the removals")
        .allow_draws(4, "GPUI draws each removal's answer and each draft core stored");
    let mut steps = Vec::new();
    stage.counted(budget, |stage| {
        line.release("change_candidate_labels");
        steps = line.drawn_at_each_answer(|| {
            stage.app.cx.run_until_parked();
            (stage.calls("change_candidate_labels").len(), stage.calls("start_import").len())
        });
        another_write_leaves(stage, &[]);
    });
    // The second removal left after core answered the first, and the import waited for it too.
    assert!(steps.contains(&(2, 0)), "{steps:?}");

    let calls = stage.calls("change_candidate_labels");
    assert!(calls[1].contains(r#"Remove { id: "label-2" }"#), "{calls:?}");
    assert_eq!(stage.calls("start_import"), [key()]);
    assert!(!stage.fills("AB 100"));
    assert!(!stage.fills("AB 200"));
    stage.finish();
}

#[gpui::test]
async fn a_second_add_keeps_the_first_added_row(_cx: &mut TestAppContext) {
    let first = label(1, "Label A");
    let mut stage = showing_labels(std::slice::from_ref(&first)).await;
    add_labels(&mut stage, 2);
    assert_eq!(stage.calls("change_candidate_labels").len(), 1);
    core_stores_next(&stage, &[first.clone(), label(2, "Label B")]);

    let budget = import_command_answer("core answers the adds")
        .allow_draws(4, "GPUI draws each add's answer and each draft core stored");
    stage.counted(budget, |stage| {
        stage.app.host.line.release("change_candidate_labels");
        stage.settle();
        another_write_leaves(stage, &[first, label(2, "Label B"), label(3, "Label C")]);
    });

    let calls = stage.calls("change_candidate_labels");
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|call| call.ends_with("[Add]")), "{calls:?}");
    for number in ["AB 100", "AB 200", "AB 300"] {
        assert!(stage.fills(number), "{number}");
    }
    stage.finish();
}
