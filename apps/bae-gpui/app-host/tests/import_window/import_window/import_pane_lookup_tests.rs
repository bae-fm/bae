//! The lookups a person makes in a folder's pane, through the whole section: *Automatic*, the
//! typed search, a pressing, a field and *Import*.

use bae_gpui_app_host::{
    folder_fixtures::{owe_identify, Reads, FIRST},
    import_fixtures::{candidate_head, candidate_summary},
};
use bae_gpui_bae_kit::{
    BridgeCandidateDraftSummary, BridgeCandidateImportStatus, BridgeError, BridgeImportPhase,
    BridgeImportStep, BridgeLabelRow, BridgeListPlace, BridgeMetadataPresentation,
    BridgePrepareStep, BridgeRawLabelEdit, BridgeSearchCards, BridgeSearchHead, BridgeSearchQuery,
    BridgeSearchSources, BridgeSearchStatus, BridgeTypedSearchHead,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_work_budgets::{
    import_pane_commit_field, import_pane_identify, import_pane_pick, import_pane_search,
    import_pane_start_import, import_pane_step, import_split_drag,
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
    stage.identify.owe_search_head(BridgeSearchHead { typed: Some(typed), signals: None });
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

/// Presses Remove on the draft's one label and then Import, while the removal waits for core.
async fn removes_a_label_and_imports() -> SectionStage {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.summary = Some(labelled_draft(vec![BridgeLabelRow {
        label: BridgeRawLabelEdit {
            id: "label-1".into(),
            name: "Label A".into(),
            catalog_number: "AB 100".into(),
        },
        place: BridgeListPlace { labelled: true, adds_row: true },
        removal_name: "Label A".into(),
    }]));
    stage.answer(reads);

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
async fn import_stops_at_a_refused_removal(_cx: &mut TestAppContext) {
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
