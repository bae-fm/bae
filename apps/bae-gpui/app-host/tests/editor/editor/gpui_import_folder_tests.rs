//! What a person does in a found folder's pane, over a fake core.

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeCandidateImages, BridgeCandidateImportStatus,
    BridgeCandidateStage, BridgeCandidateTracks, BridgeCandidateUnplayedFiles, BridgeCoverFetch,
    BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeDurationClock, BridgeError,
    BridgeErrorCategory, BridgeImportCandidateHead, BridgeMappingImage, BridgeMetadataPresentation,
    BridgePaneCommand, BridgePaneFailure, BridgeSheetBindingOffer, BridgeSheetGroup,
    BridgeSheetPlace, BridgeTrackChange, BridgeTrackSide, BridgeTrackSource, BridgeTrackTableRow,
    BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_work_budgets::{failure_details_open, pressing_answer, read_failure, WorkBudget};
use gpui::{Modifiers, MouseButton, TestAppContext};

use super::{
    import_folder_stage::{FolderStage, Reads, FIRST, SECOND},
    release_table_fixtures::{assert_focus_order, named, one_side, owned, preview, track_row},
    sheet_caption_part::{container, offer, one_line_sheet},
};
use crate::test_strings::strings_in;

const PRESSING: &str = "pressing:MusicBrainz:hr-1042-mb";
const PICK: &str = "select_candidate_release";

pub(super) fn unreadable() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::Import,
        detail: "the disc would not read".into(),
    }
}

/// The pane on Find online, listing the matches.
pub(super) async fn searching() -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::FindOnline));
    stage
}

#[gpui::test]
async fn a_folder_with_no_pictures_has_no_images_heading(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.images = Some(BridgeCandidateImages { images: Vec::new() });
    stage.answer(reads);

    assert!(!stage.window.paints("Images"));
    stage.finish();
}

#[gpui::test]
async fn a_folder_with_no_other_files_has_no_files_heading(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    let none = BridgeCandidateUnplayedFiles { rows: Vec::new() };
    stage.candidates.files.answer(FIRST.to_vec(), Some(none));
    stage.window.app.settle().unwrap();

    assert!(!stage.window.paints("Files"));
    stage.finish();
}

#[gpui::test]
async fn a_failed_pick_leaves_the_pane_as_it_was(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(unreadable()));
    let line = stage.window.app.host.line.clone();
    line.hold(PICK);

    stage.window.input("Pick a pressing", |input| input.click(PRESSING));
    stage.window.app.counted(pressing_answer("Core refuses the pick"), |_| line.release(PICK));

    // The row states why, and nothing else of the pane changed.
    let picks = stage.picks.clone();
    let failure = stage.window.app.cx.update(|cx| picks.read(cx).failure(FIRST).cloned());
    let failure = failure.expect("the row states a failure");
    assert_eq!(failure.release.key, "hr-1042-mb");
    assert!(!failure.error.line.is_empty());
    assert!(stage.errors.borrow().is_empty());
    let pane = stage.pane.clone();
    stage.window.app.cx.update(|cx| {
        assert!(!picks.read(cx).is_applying(FIRST));
        let shown = pane.read(cx).shown(cx).expect("the folder shows");
        let head = shown.head.read(cx).as_ref().expect("the folder is listed");
        let BridgeCandidateStage::Drafting { pane_failure, .. } = &head.stage else {
            panic!("the folder is being drafted");
        };
        assert!(pane_failure.is_none());
        let summary = shown.summary.read(cx).clone().expect("the draft has a summary");
        assert_eq!(summary.metadata_draft.album_title, "Northern Sound");
    });
    assert!(stage.window.shows(PRESSING));
    stage.finish();
}

#[gpui::test]
async fn unseeded_candidate_keeps_mapping_visible(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "", BridgeMetadataPresentation::Draft);
    let summary = reads.summary.as_mut().expect("the draft has a summary");
    summary.metadata_draft_is_blank = true;

    stage.answer(reads);

    assert!(stage.fills("Track Title 1"));
    assert!(stage.fills("Track Title 2"));
    // A blank draft has nothing to import.
    assert!(!stage.window.shows("release-editor-identify-import"));
    stage.finish();
}

#[gpui::test]
async fn match_lists_appear_inline_until_identity_settles(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    assert!(stage.window.shows(PRESSING));
    assert!(!stage.window.shows("release-editor-identify-search"));

    // A stored pick settles the identity: core opens the pane on the draft.
    let reads = Reads::draft(FIRST, "Low Tide Hours", BridgeMetadataPresentation::Draft);
    stage.window.app.counted(WorkBudget::discrete("The pick is stored"), |_| {
        stage.candidates.head.answer(FIRST.to_vec(), Some(reads.head));
    });

    assert!(!stage.window.shows(PRESSING));
    assert!(stage.fills("Northern Sound"));
    stage.finish();
}

/// The sheet of one FILE line over `disc.flac`, bound to it or not.
fn sheet(bound: bool) -> BridgeSheetGroup {
    let options = vec![offer("disc.flac", "Disc audio.flac", BridgeSheetBindingOffer::Offered)];
    let mut sheet = one_line_sheet(container("disc.flac", "Disc audio.flac"), options);
    if !bound {
        let requested = vec!["Disc audio.wav".into()];
        sheet.bound = bae_gpui_bae_kit::BridgeSheetBound::Unresolved { requested };
        let bae_gpui_bae_kit::BridgeSheetLines::One { reference } = &mut sheet.bound_audio else {
            panic!("the sheet has one FILE line");
        };
        reference.bound = None;
    }
    sheet
}

/// Two rows the bound sheet cuts, on one side.
fn sheet_sides() -> Vec<BridgeTrackTableSide> {
    let rows: Vec<BridgeTrackTableRow> = (1..=2)
        .map(|number| {
            let mut row = track_row(number);
            let start =
                BridgeDurationClock { negative: false, hours: None, minutes: number, seconds: 0 };
            row.source = BridgeTrackSource::SheetSlice { start };
            row.audition = preview("disc.flac", false);
            row
        })
        .collect();
    let runs = vec![BridgeTrackTableRun::Sheet { sheet: sheet(true), rows }];
    vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]
}

/// The pane over a draft whose table is `sides`.
async fn over(sides: Vec<BridgeTrackTableSide>) -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.tracks = Some(BridgeCandidateTracks { sides });
    reads.images = None;
    stage.answer(reads);
    stage
}

fn answer_tracks(stage: &mut FolderStage, sides: Vec<BridgeTrackTableSide>) {
    stage.window.app.counted(WorkBudget::discrete("Core answers the table"), |_| {
        stage.candidates.tracks.answer(FIRST.to_vec(), Some(BridgeCandidateTracks { sides }));
    });
}

#[gpui::test]
async fn binding_a_sheet_is_written(_cx: &mut TestAppContext) {
    let unbound =
        vec![BridgeTrackTableRun::Sheet { sheet: sheet(false), rows: vec![track_row(1)] }];
    let mut stage =
        over(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs: unbound }]).await;

    stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
    stage.window.input("Pick the container", |input| input.click("menu-line-0"));

    let calls = stage.calls("set_sheet_binding");
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].arguments,
        format!("{FIRST:?}, \"disc.cue\", \"Disc audio.wav\", Some(\"disc.flac\")")
    );
    // The pane shows what it was handed until the next read replaces it whole.
    assert!(!stage.fills("Track Title 2"));
    answer_tracks(&mut stage, sheet_sides());
    assert!(stage.fills("Track Title 2"));
    assert!(stage.window.shows("sheet-audio-disc.cue"));
    stage.finish();
}

#[gpui::test]
async fn naming_an_unmatched_row_writes_the_row(_cx: &mut TestAppContext) {
    let mut unnamed = track_row(2);
    unnamed.track.title = String::new();
    let mut stage = over(one_side(vec![track_row(1), unnamed.clone()])).await;

    stage.window.input("Focus the unnamed row", |input| input.click("track-title-track-2"));
    stage.type_text("Hidden Track");
    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));

    let calls = stage.calls("change_candidate_track");
    assert_eq!(calls.len(), 1);
    let (id, file) = (&unnamed.track.id, &unnamed.track.file);
    let change = BridgeTrackChange::Title { title: "Hidden Track".into() };
    assert_eq!(calls[0].arguments, format!("{FIRST:?}, {id:?}, {file:?}, {change:?}"));
    stage.finish();
}

#[gpui::test]
async fn files_and_containers_give_track_rows(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1), track_row(2)])).await;
    assert!(stage.fills("Track Title 1"));
    assert!(stage.fills("Track Title 2"));

    // An inactive CUE sheet leaves one whole container track.
    let unbacked =
        vec![BridgeTrackTableRun::Sheet { sheet: sheet(false), rows: vec![track_row(1)] }];
    answer_tracks(
        &mut stage,
        vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs: unbacked }],
    );
    assert!(stage.fills("Track Title 1"));
    assert!(!stage.fills("Track Title 2"));
    stage.finish();
}

#[gpui::test]
async fn leaving_release_fields_writes_each_distinct_year(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;

    for (field, year) in [("album-year", "2001"), ("release-year", "2011")] {
        stage.window.input("Focus a year", |input| input.click(field));
        stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
        stage.type_text(year);
    }
    stage.window.input("Leave the field", |input| input.click("track-title-track-1"));

    let written: Vec<_> =
        stage.calls("set_candidate_edit_field").into_iter().map(|call| call.arguments).collect();
    assert_eq!(
        written,
        [format!("{FIRST:?}, AlbumYear, \"2001\""), format!("{FIRST:?}, PressingYear, \"2011\""),]
    );
    // The pane holds no copy of the form: it shows what core last answered.
    let pane = stage.pane.clone();
    stage.window.app.cx.update(|cx| {
        let shown = pane.read(cx).shown(cx).expect("the folder shows");
        let summary = shown.summary.read(cx).clone().expect("the draft has a summary");
        assert_eq!(summary.metadata_draft.album_year, "1987");
    });
    stage.finish();
}

#[gpui::test]
async fn auditioning_a_row_plays_its_audio(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;

    stage.window.input("Play the second row", |input| input.click("track-audition-track-2"));

    let played = stage.calls("preview_play");
    assert_eq!(played.len(), 1);
    assert!(played[0].arguments.contains("name: \"disc.flac\""), "{}", played[0].arguments);
    let mut sides = sheet_sides();
    let BridgeTrackTableRun::Sheet { rows, .. } = &mut sides[0].runs[0] else {
        panic!("the side is the sheet's");
    };
    rows[1].audition = preview("disc.flac", true);
    answer_tracks(&mut stage, sides);

    stage.window.input("Stop it", |input| input.click("track-audition-track-2"));
    assert_eq!(stage.calls("preview_stop").len(), 1);
    stage.finish();
}

#[gpui::test]
async fn assigning_a_cue_to_a_disc(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;

    stage.window.input("Open the sides and discs", |input| input.click("sheet-place-disc.cue"));
    stage.window.input("Pick Disc 2", |input| input.click("menu-line-1"));

    let side = bae_gpui_bae_kit::BridgeMediumSide { medium: 2, side: 1 };
    let calls = stage.calls("set_sheet_place");
    assert_eq!(calls.len(), 1);
    let place = BridgeSheetPlace::On { side };
    assert_eq!(calls[0].arguments, format!("{FIRST:?}, \"disc.cue\", {place:?}"));
    stage.finish();
}

#[gpui::test]
async fn ignoring_a_cue(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;

    stage.window.input("Open the sides and discs", |input| input.click("sheet-place-disc.cue"));
    stage.window.input("Ignore the sheet", |input| input.click("menu-line-3"));

    let calls = stage.calls("set_sheet_place");
    assert_eq!(calls.len(), 1);
    let place = BridgeSheetPlace::Ignored;
    assert_eq!(calls[0].arguments, format!("{FIRST:?}, \"disc.cue\", {place:?}"));
    // Its container is loose audio again.
    answer_tracks(&mut stage, one_side(vec![track_row(1)]));
    assert!(!stage.window.shows("sheet-place-disc.cue"));
    assert!(!stage.fills("Track Title 2"));
    stage.finish();
}

#[gpui::test]
async fn applying_metadata_sources_writes_both_sources(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;

    stage
        .window
        .input("Open the Metadata menu", |input| input.click("release-editor-identify-metadata"));
    stage.window.input("Reset to file metadata", |input| input.click("menu-line-0"));
    stage.confirm();
    assert_eq!(stage.calls("read_candidate_file_tags").len(), 1);

    stage.open_find_online("Search", "release-editor-identify-search");
    stage.window.input("Back to identification", |input| input.click("find-online-automatic"));
    stage.pick_a_pressing();
    assert_eq!(stage.calls(PICK).len(), 1);
    stage.finish();
}

#[gpui::test]
async fn the_commit_bar_offers_import_or_retry(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    assert!(stage.window.paints("Import"));
    assert!(!stage.window.paints("Retry import"));

    let mut head = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft).head;
    head.import_status = Some(BridgeCandidateImportStatus::Error { error: unreadable() });
    stage.window.app.counted(WorkBudget::discrete("The import fails"), |_| {
        stage.candidates.head.answer(FIRST.to_vec(), Some(head));
    });
    assert!(stage.window.paints("Retry import"));

    stage.window.input("Retry", |input| input.click("release-editor-identify-import"));
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_the_text_a_field_shows_to_be_stored(_cx: &mut TestAppContext) {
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
    assert_eq!(stage.errors.borrow().len(), 1);

    // The field was left and still shows the text, which the next press sends again.
    stage.window.input("Import again", |input| input.click("release-editor-identify-import"));
    assert_eq!(stage.calls("set_candidate_edit_field").len(), 2);
    assert!(stage.imported.borrow().is_empty());
    assert_eq!(stage.errors.borrow().len(), 2);

    stage
        .window
        .input("Import once core stores it", |input| input.click("release-editor-identify-import"));
    assert_eq!(stage.calls("set_candidate_edit_field").len(), 3);
    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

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
            pane.update(cx, |pane, cx| pane.selection_changed(Some(SECOND.to_vec()), cx));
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
fn place_the_sheet(stage: &mut FolderStage) {
    stage.window.input("Open the sides and discs", |input| input.click("sheet-place-disc.cue"));
    stage.window.input("Pick Disc 2", |input| input.click("menu-line-1"));
}

/// Gives the sheet of the draft's table its audio.
fn bind_the_sheet(stage: &mut FolderStage) {
    stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
    stage.window.input("Pick the container", |input| input.click("menu-line-0"));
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
    assert_eq!(stage.errors.borrow().len(), 1);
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

#[gpui::test]
async fn an_import_waits_for_a_sheet_binding(_cx: &mut TestAppContext) {
    let unbound =
        vec![BridgeTrackTableRun::Sheet { sheet: sheet(false), rows: vec![track_row(1)] }];
    let mut stage =
        over(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs: unbound }]).await;
    import_while_owed(&mut stage, "set_sheet_binding", bind_the_sheet);

    answer_owed_write(&mut stage, "set_sheet_binding");

    assert_eq!(*stage.imported.borrow(), [FIRST.to_vec()]);
    stage.finish();
}

#[gpui::test]
async fn an_import_waits_for_a_dropped_cover(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    import_while_owed(&mut stage, "set_candidate_cover", |stage| {
        take_the_picture(stage);
        drop_on_the_cover(stage);
    });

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

#[gpui::test]
async fn an_import_does_not_wait_for_another_folders_cover(_cx: &mut TestAppContext) {
    let mut stage = leaving_a_folder_whose_cover_is_owed().await;

    stage.window.input("Import", |input| input.click("release-editor-identify-import"));

    assert_eq!(*stage.imported.borrow(), [SECOND.to_vec()]);
    answer_owed_write(&mut stage, "set_candidate_cover");
    stage.finish();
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

fn type_an_album_title(stage: &mut FolderStage) {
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

/// The head of the folder, whose last command in the pane failed.
fn failed_head(opens_on: BridgeMetadataPresentation) -> BridgeImportCandidateHead {
    let mut head = Reads::draft(FIRST, "Northern Sound", opens_on).head;
    let BridgeCandidateStage::Drafting { pane_failure, .. } = &mut head.stage else {
        panic!("the folder is being drafted");
    };
    *pane_failure = Some(pane_failure_of_the_tags());
    head
}

fn pane_failure_of_the_tags() -> BridgePaneFailure {
    BridgePaneFailure { command: BridgePaneCommand::ReadFileTags, error: unreadable() }
}

/// How many times the pane states why its command failed.
fn times_stated(stage: &mut FolderStage) -> usize {
    let line = pane_failure_of_the_tags()
        .localized_line(&strings_in("en-US"))
        .expect("the failure is worded");
    stage.window.times_painted(&line)
}

/// Presses the *Details* at `id`, whose alert states the cause of [`unreadable`].
fn open_details(stage: &mut FolderStage, id: &'static str) {
    stage.window.counted(failure_details_open(), |input| input.click(id));
    assert!(stage.window.paints("the disc would not read"));
}

#[gpui::test]
async fn a_failed_command_is_stated_once_with_its_details(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;

    stage.window.app.counted(WorkBudget::discrete("The command fails"), |_| {
        let head = failed_head(BridgeMetadataPresentation::Draft);
        stage.candidates.head.answer(FIRST.to_vec(), Some(head));
    });

    assert_eq!(times_stated(&mut stage), 1);
    assert!(stage.window.shows("import-pane-error-details"));
    open_details(&mut stage, "import-pane-error-details");
    stage.finish();
}

#[gpui::test]
async fn a_failed_command_is_stated_once_on_find_online(_cx: &mut TestAppContext) {
    let mut stage = searching().await;

    stage.window.app.counted(WorkBudget::discrete("The command fails"), |_| {
        let head = failed_head(BridgeMetadataPresentation::FindOnline);
        stage.candidates.head.answer(FIRST.to_vec(), Some(head));
    });

    assert_eq!(times_stated(&mut stage), 1);
    assert!(!stage.window.shows("import-pane-error-details"));
    assert!(stage.window.shows("find-online-failure-details"));
    open_details(&mut stage, "find-online-failure-details");
    stage.finish();
}

/// Asserts that the pane states a failed read once, in the notice whose *Details* at
/// `details` opens the cause.
fn states_the_failed_read(stage: &mut FolderStage, details: &'static str) {
    let line = unreadable().localized_line(&strings_in("en-US")).expect("the failure is worded");
    assert_eq!(stage.window.times_painted(&line), 1);
    assert!(stage.window.shows(details));
    open_details(stage, details);
}

#[gpui::test]
async fn a_failed_read_of_the_run_is_stated_with_its_details(_cx: &mut TestAppContext) {
    let mut stage = searching().await;

    let failing = read_failure("The read of the run fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_runtime(unreadable()));

    states_the_failed_read(&mut stage, "find-online-runtime-error-details");
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_matches_is_stated_with_its_details(_cx: &mut TestAppContext) {
    let mut stage = searching().await;

    let failing = read_failure("The read of the matches fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_cards(unreadable()));

    states_the_failed_read(&mut stage, "find-online-cards-error-details");
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_search_is_stated_with_its_details(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.window.input("Open Search", |input| input.click("find-online-search"));

    let failing = read_failure("The read of the search fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_search_cards(unreadable()));

    states_the_failed_read(&mut stage, "find-online-search-error-details");
    stage.finish();
}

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

/// Drags the folder's picture and holds it, past the distance that starts a drag.
pub(super) fn take_the_picture(stage: &mut FolderStage) {
    take_the_tile(stage, "import-image-button-cover.jpg");
}

/// Drags the picture at `id` and holds it, past the distance that starts a drag.
fn take_the_tile(stage: &mut FolderStage, id: &'static str) {
    let visual = &mut stage.window.input.visual;
    let tile = visual.debug_bounds(id).expect("the picture shows");
    let cover = visual.debug_bounds("release-editor-cover").expect("the cover shows");
    let taking = WorkBudget::discrete("Drag the picture to the cover")
        .allow_draws(3, "GPUI draws the press, the drag and its preview");
    stage.window.counted(taking, |input| {
        input.visual.simulate_mouse_down(tile.center(), MouseButton::Left, Modifiers::none());
        input.visual.simulate_mouse_move(
            cover.center(),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
    });
}

/// Lets the picture go over the cover the window shows.
pub(super) fn drop_on_the_cover(stage: &mut FolderStage) {
    let cover =
        stage.window.input.visual.debug_bounds("release-editor-cover").expect("the cover shows");
    let dropping = WorkBudget::discrete("Drop the picture")
        .allow_draws(3, "GPUI draws the move, the release and core's answer");
    stage.window.counted(dropping, |input| {
        let visual = &mut input.visual;
        visual.simulate_mouse_move(cover.center(), Some(MouseButton::Left), Modifiers::none());
        visual.simulate_mouse_up(cover.center(), MouseButton::Left, Modifiers::none());
    });
}

#[gpui::test]
async fn a_picture_dragged_onto_the_cover_becomes_it(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;

    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);

    let calls = stage.calls("set_candidate_cover");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].arguments.contains("cover.jpg"), "{}", calls[0].arguments);
    stage.finish();
}

#[gpui::test]
async fn a_second_drop_on_the_cover_waits_for_the_one_core_owes(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    let images = &mut reads.images.as_mut().expect("the folder has a picture").images;
    let back = BridgeMappingImage {
        file_id: "back.jpg".into(),
        name: "back.jpg".into(),
        ..images[0].clone()
    };
    images.push(back);
    stage.answer(reads);
    let line = stage.window.app.host.line.clone();
    line.hold("set_candidate_cover");

    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);
    take_the_tile(&mut stage, "import-image-button-back.jpg");
    drop_on_the_cover(&mut stage);
    assert_eq!(stage.calls("set_candidate_cover").len(), 1);
    stage.window.app.counted(WorkBudget::discrete("Core stores the cover"), |_| {
        line.release("set_candidate_cover");
    });

    let calls = stage.calls("set_candidate_cover");
    assert_eq!(calls.len(), 2);
    assert!(calls[1].arguments.contains("back.jpg"), "{}", calls[1].arguments);
    stage.finish();
}

#[gpui::test]
async fn a_refused_cover_is_told_after_the_person_leaves_the_folder(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.importer.failures.lock().unwrap().push_back(unreadable());
    let line = stage.window.app.host.line.clone();
    line.hold("set_candidate_cover");

    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);
    stage.select(SECOND);
    stage.answer(Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft));
    stage.window.app.counted(WorkBudget::discrete("Core refuses the cover"), |_| {
        line.release("set_candidate_cover");
    });

    assert_eq!(stage.errors.borrow().len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_picture_dragged_from_another_candidate_sends_no_call(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;

    take_the_picture(&mut stage);
    stage.select(SECOND);
    stage.answer(Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft));
    drop_on_the_cover(&mut stage);

    assert!(stage.calls("set_candidate_cover").is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_click_on_the_cover_opens_its_sheet_for_the_candidate(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;

    let opening = WorkBudget::discrete("Change cover")
        .allow_draws(3, "GPUI draws the press, the release and the sheet");
    stage.window.counted(opening, |input| input.click("release-editor-cover"));
    let request = BridgeCoverGalleryRequest { candidate_key: FIRST.to_vec(), focus: None };
    let gallery = BridgeCoverGallery {
        fetch: BridgeCoverFetch::NotFetched,
        groups: Vec::new(),
        shows_strip: false,
        shown: None,
    };
    let answering = WorkBudget::discrete("The sheet's pictures answer")
        .allow_draws(2, "GPUI draws the answer and the sheet's height for it");
    stage.window.app.counted(answering, |_| {
        stage.cover_reads.galleries.answer(request, Some(gallery));
    });

    assert!(stage.window.paints("Change cover"));
    stage.finish();
}

#[gpui::test]
async fn the_folder_button_shows_each_folder_core_lists(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    let folders = vec![b"/watch/first/disc-1".to_vec(), b"/watch/first/disc-2".to_vec()];
    stage.importer.source_folders.lock().unwrap().set(FIRST.to_vec(), vec![Ok(folders.clone())]);

    stage.window.input("Show in file manager", |input| input.click("import-folder-line-show"));

    assert_eq!(stage.calls("candidate_source_folders").len(), 1);
    assert_eq!(*stage.shown.borrow(), folders);
    stage.finish();
}

#[gpui::test]
async fn the_pane_names_its_controls_in_order(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();

    let controls = [
        ("Button", "Found"),
        ("Button", "Show in file manager"),
        ("Button", "Automatic"),
        ("Button", "Search"),
        ("Button", "Metadata"),
        ("Button", "Import"),
        ("Button", "Change cover"),
        ("TextInput", "Album title"),
        ("Button", "Album artist"),
        ("TextInput", "Album year"),
    ];
    assert_eq!(named(&mut stage.window)[..controls.len()], owned(&controls));
    assert_focus_order(&mut stage.window, &controls);
    stage.finish();
}
