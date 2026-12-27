//! What a person does in a found folder's pane, over a fake core.

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeAudioFile, BridgeCandidateCards,
    BridgeCandidateDraftSummary, BridgeCandidateImportStatus, BridgeCandidateRuntimeSnapshot,
    BridgeCandidateStage, BridgeCandidateTracks, BridgeCandidateUnplayedFiles, BridgeCoverFetch,
    BridgeCreditPlace, BridgeCredited, BridgeCreditsEdit, BridgeDurationClock, BridgeError,
    BridgeErrorCategory, BridgeIdentifyState, BridgeImportCandidateHead, BridgeLookupCatalog,
    BridgeLookupRef, BridgeMappingFileRow, BridgeMappingImage, BridgeMetadataPresentation,
    BridgeMetadataProvenance, BridgePaneCommand, BridgePaneFailure, BridgePressingLink,
    BridgeReleaseLink, BridgeSheetBindingOffer, BridgeSheetBound, BridgeSheetGroup,
    BridgeSheetLine, BridgeSheetLineChoices, BridgeSheetLineId, BridgeSheetLineOptions,
    BridgeSheetLines, BridgeSheetPlace, BridgeShownIdentifyState, BridgeTrackArtistDisplay,
    BridgeTrackAudition, BridgeTrackChange, BridgeTrackSide, BridgeTrackSource,
    BridgeTrackTableRow, BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_work_budgets::{
    failure_details_open, import_pane_remove_typed_track, pressing_answer, read_failure, WorkBudget,
};
use gpui::TestAppContext;

use super::{
    gpui_import_write_wait_tests::answer_owed_write,
    import_folder_stage::{owe_identify, FolderStage, Reads, FIRST, SECOND},
    release_table_fixtures::{assert_focus_order, named, one_side, owned, preview, track_row},
    sheet_caption_part::{container, disc, offer, one_line_sheet},
};
use crate::{import_fixtures::candidate_summary, test_strings::strings_in};
use bae_gpui_app_host::{
    component_window::{self, drag_to_the_cover},
    credit_fixtures::{field_of, picked, typed},
};

pub(super) const PRESSING: &str = "pressing:MusicBrainz:hr-1042-mb";
pub(super) const PICK: &str = "select_candidate_release";
const ROW_GONE: &str =
    "Could not change that track: That row no longer exists, so bae did not save your text.";

pub(super) fn unreadable() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Import, "the disc would not read")
}

/// The pane on Find online, listing the matches.
pub(super) async fn searching() -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::FindOnline));
    stage
}

/// The head, as `Debug` writes it, and the summary of the folder the pane shows.
fn shown_release(stage: &mut FolderStage) -> (String, BridgeCandidateDraftSummary) {
    let pane = stage.pane.clone();
    stage.window.app.cx.update(|cx| {
        let shown = pane.read(cx).shown(cx).expect("the folder shows");
        let head = format!("{:?}", shown.head.read(cx));
        (head, shown.summary.read(cx).clone().expect("the draft has a summary"))
    })
}

#[gpui::test]
async fn a_failed_pick_leaves_the_pane_as_it_was(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(unreadable()));
    let line = stage.window.app.host.line.clone();
    line.hold(PICK);
    let before = shown_release(&mut stage);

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
    assert_eq!(format!("{:?}", shown_release(&mut stage)), format!("{before:?}"));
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

    // With nothing to look up and no matches, the pane says so.
    let state = BridgeIdentifyState::ManualOnly { track_count: 2, run: None };
    stage.identify.owe_runtime(BridgeCandidateRuntimeSnapshot {
        identify_state: BridgeShownIdentifyState::State { state },
        has_groups: false,
    });
    stage.identify.owe_cards(BridgeCandidateCards { groups: Vec::new() });
    stage.window.app.settle().unwrap();
    assert!(stage.window.paints("No Disc ID, barcode, or catalog number found"));
    owe_identify(&stage.identify);
    stage.window.app.settle().unwrap();
    assert!(stage.window.shows(PRESSING));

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
pub(super) fn sheet(bound: bool) -> BridgeSheetGroup {
    let mut sheet = one_line_sheet(container("disc.flac", "Disc audio.flac"), Vec::new());
    let BridgeSheetLines::One { line } = &mut sheet.bound_audio else {
        panic!("the sheet has one FILE line");
    };
    line.choices = BridgeSheetLineChoices::ReadOnOpen;
    if !bound {
        line.bound = None;
        let requested = vec!["Disc audio.wav".into()];
        sheet.bound = BridgeSheetBound::Unresolved { requested };
    }
    sheet
}

/// The FILE line of [`sheet`], as the read of its choices names it.
fn sheet_line() -> BridgeSheetLineId {
    BridgeSheetLineId {
        candidate_key: FIRST.to_vec(),
        sheet_id: "disc.cue".into(),
        file_reference: "Disc audio.wav".into(),
    }
}

/// Core answers that the FILE line of [`sheet`] can play from `disc.flac`.
fn answer_sheet_line(stage: &mut FolderStage) {
    let options = vec![offer("disc.flac", "Disc audio.flac", BridgeSheetBindingOffer::Offered)];
    stage.window.app.counted(WorkBudget::discrete("Core answers the line's choices"), |_| {
        stage.candidates.sheet_lines.answer(sheet_line(), Some(BridgeSheetLineOptions { options }));
    });
}

/// Gives the FILE line of [`sheet`] its audio, from the menu that reads its choices.
pub(super) fn bind_the_sheet(stage: &mut FolderStage) {
    stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
    answer_sheet_line(stage);
    stage.window.input("Pick the container", |input| input.click("menu-line-0"));
}

/// Two rows the bound sheet cuts, on one side.
pub(super) fn sheet_sides() -> Vec<BridgeTrackTableSide> {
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
pub(super) async fn over(sides: Vec<BridgeTrackTableSide>) -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft);
    reads.tracks = Some(BridgeCandidateTracks { sides });
    reads.images = None;
    stage.answer(reads);
    stage
}

/// Core answers the album's artists as `credits`.
pub(super) fn answer_album_artists(stage: &mut FolderStage, credits: &[BridgeCredited]) {
    stage.window.app.counted(WorkBudget::discrete("Core answers the album's artists"), |_| {
        stage.candidates.album_artists.answer(FIRST.to_vec(), field_of(credits));
    });
}

fn answer_tracks(stage: &mut FolderStage, sides: Vec<BridgeTrackTableSide>) {
    stage.window.app.counted(WorkBudget::discrete("Core answers the table"), |_| {
        stage.candidates.tracks.answer(FIRST.to_vec(), Some(BridgeCandidateTracks { sides }));
    });
}

fn answer_summary(stage: &mut FolderStage, summary: BridgeCandidateDraftSummary) {
    stage.window.app.counted(WorkBudget::discrete("Core answers the summary"), |_| {
        stage.candidates.summary.answer(FIRST.to_vec(), Some(summary));
    });
}

#[gpui::test]
async fn binding_a_sheet_is_written(_cx: &mut TestAppContext) {
    let unbound =
        vec![BridgeTrackTableRun::Sheet { sheet: sheet(false), rows: vec![track_row(1)] }];
    let mut stage =
        over(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs: unbound }]).await;

    assert!(stage.calls("subscribe_sheet_line_choices").is_empty(), "the pane reads no choices");
    bind_the_sheet(&mut stage);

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
    assert_eq!(stage.window.popup_value("Audio file"), "Disc audio.flac");
    stage.finish();
}

/// The pop-up of a FILE line reads what the line can play from while it is open, says that it is
/// reading until core answers, and says so when the read fails.
#[gpui::test]
async fn the_audio_pop_up_reads_its_choices_while_it_is_open(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    let open = |stage: &mut FolderStage| {
        stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
    };

    open(&mut stage);
    assert_eq!(stage.calls("subscribe_sheet_line_choices").len(), 1);
    assert!(stage.window.paints("Reading…"));
    answer_sheet_line(&mut stage);
    assert!(!stage.window.paints("Reading…"));
    assert!(stage.window.paints("Describes nothing"));
    stage.window.input("Escape", |input| input.visual.simulate_keystrokes("escape"));

    // The read ended with its menu, so the menu opens another.
    open(&mut stage);
    assert_eq!(stage.calls("subscribe_sheet_line_choices").len(), 2);
    stage.window.app.counted(read_failure("Core cannot read the choices"), |_| {
        stage.candidates.sheet_lines.fail(unreadable());
    });
    assert!(stage.window.paints("Could not read your library"));
    stage.window.input("Choose Details…", |input| input.click("menu-line-1"));
    assert_eq!(stage.errors.borrow().len(), 1);
    stage.finish();
}

/// [`sheet`] with two FILE lines, each bound and each with choices to read.
fn sheet_of_two_lines() -> BridgeSheetGroup {
    let mut sheet = sheet(true);
    let lines = ["First.wav", "Second.wav"].map(|line| BridgeSheetLine {
        file_reference: line.into(),
        bound: Some(container("disc.flac", "Disc audio.flac")),
        choices: BridgeSheetLineChoices::ReadOnOpen,
    });
    sheet.bound_audio = BridgeSheetLines::Several { lines: lines.into() };
    sheet
}

/// Core answers that the line `file_reference` of [`sheet_of_two_lines`] can play from one file,
/// named `name`.
fn answer_line(stage: &mut FolderStage, file_reference: &str, name: &str) {
    let id = BridgeSheetLineId { file_reference: file_reference.into(), ..sheet_line() };
    let options = vec![offer(name, name, BridgeSheetBindingOffer::Offered)];
    stage.window.app.counted(WorkBudget::discrete("Core answers the line's choices"), |_| {
        stage.candidates.sheet_lines.answer(id, Some(BridgeSheetLineOptions { options }));
    });
}

/// Each FILE line of a sheet with several has a submenu, which reads its line's choices as it
/// opens. One that a key opened highlights its first choice when the choices arrive, also after a
/// failed read.
#[gpui::test]
async fn a_lines_submenu_reads_its_choices_as_it_opens(_cx: &mut TestAppContext) {
    let runs =
        vec![BridgeTrackTableRun::Sheet { sheet: sheet_of_two_lines(), rows: vec![track_row(1)] }];
    let mut stage = over(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]).await;
    let keys = |stage: &mut FolderStage, keys: &str| {
        for key in keys.split(' ') {
            stage.window.input("Press a key", |input| input.visual.simulate_keystrokes(key));
        }
    };

    stage.window.input("Open the audio menu", |input| input.click("sheet-audio-disc.cue"));
    assert!(stage.calls("subscribe_sheet_line_choices").is_empty(), "no line's submenu is open");
    keys(&mut stage, "down right");
    assert!(stage.window.paints("Reading…"));
    answer_line(&mut stage, "First.wav", "first.flac");
    assert!(stage.window.paints("first.flac"));

    keys(&mut stage, "left down right");
    assert!(stage.window.paints("Reading…"));
    answer_line(&mut stage, "Second.wav", "second.flac");
    assert!(stage.window.paints("second.flac"));
    assert!(!stage.window.paints("first.flac"));
    let reads = stage.calls("subscribe_sheet_line_choices");
    assert_eq!(reads.len(), 1, "the read moves to the second line");

    // A failed read runs again as its submenu reopens, and its first choice takes the highlight.
    keys(&mut stage, "left up right");
    stage.window.app.counted(read_failure("Core cannot read the choices"), |_| {
        stage.candidates.sheet_lines.fail(unreadable());
    });
    assert!(stage.window.paints("Could not read your library"));
    keys(&mut stage, "left right");
    assert!(stage.window.paints("Reading…"));
    answer_line(&mut stage, "First.wav", "first.flac");

    keys(&mut stage, "enter");
    let calls = stage.calls("set_sheet_binding");
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].arguments,
        format!("{FIRST:?}, \"disc.cue\", \"First.wav\", Some(\"first.flac\")")
    );
    stage.finish();
}

#[gpui::test]
async fn the_audio_pop_up_closes_with_its_caption(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
    assert!(stage.window.paints("Reading…"));

    answer_tracks(&mut stage, one_side(vec![track_row(1)]));

    assert!(!stage.window.shows("sheet-audio-disc.cue"));
    assert!(!stage.window.paints("Reading…"));
    stage.finish();
}

#[gpui::test]
async fn naming_an_unmatched_row_writes_the_row(_cx: &mut TestAppContext) {
    let mut unnamed = track_row(2);
    unnamed.track.title = String::new();
    let mut stage = over(one_side(vec![track_row(1), unnamed.clone()])).await;
    let untitled = |count| {
        let mut summary = candidate_summary("Northern Sound", "1987");
        summary.untitled_track_count = count;
        summary
    };
    answer_summary(&mut stage, untitled(1));
    assert!(stage.window.paints("1 row still has no name"));

    stage.window.input("Focus the unnamed row", |input| input.click("track-title-track-2"));
    stage.type_text("Hidden Track");
    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));

    let calls = stage.calls("change_candidate_track");
    assert_eq!(calls.len(), 1);
    let (id, file) = (&unnamed.track.id, &unnamed.track.file);
    let change = BridgeTrackChange::Title { title: "Hidden Track".into() };
    assert_eq!(calls[0].arguments, format!("{FIRST:?}, {id:?}, {file:?}, {change:?}"));

    // Core's next read answers the bar.
    let mut named = unnamed.clone();
    named.track.title = "Hidden Track".into();
    answer_summary(&mut stage, untitled(0));
    answer_tracks(&mut stage, one_side(vec![track_row(1), named]));
    assert!(!stage.window.paints("1 row still has no name"));
    assert!(!stage.window.paints("0 rows still have no name"));
    assert!(stage.fills("Track Title 1"));
    assert!(stage.fills("Hidden Track"));
    stage.finish();
}

const TRACK: &str = "change_candidate_track";

#[gpui::test]
async fn an_artist_pick_keeps_the_typed_title(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    let mut titled = track_row(1);
    titled.track.title = "Hidden Track".into();
    let mut credited = titled.clone();
    let field = field_of(&[typed("Guest Four")]).expect("a credit makes a field");
    credited.artist = BridgeTrackArtistDisplay::Own { field };
    // Core's answer to each change is a draft that has it.
    let line = stage.window.app.host.line.clone();
    let (candidates, after) = (stage.candidates.clone(), line.clone());
    line.hold(TRACK);
    line.change_on_next_write(TRACK, move || {
        let sides = one_side(vec![titled]);
        candidates.tracks.answer(FIRST.to_vec(), Some(BridgeCandidateTracks { sides }));
        after.change_on_next_write(TRACK, move || {
            let sides = one_side(vec![credited]);
            candidates.tracks.answer(FIRST.to_vec(), Some(BridgeCandidateTracks { sides }));
        });
    });

    stage.window.input("Focus the track's title", |input| input.click("track-title-track-1"));
    stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
    stage.type_text("Hidden Track");
    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));
    assert_eq!(stage.calls(TRACK).len(), 1);
    // The row's field is drawn after the release's, which shares its id.
    stage.window.input("Open the track's artists", |input| input.click("album-artist-field"));
    stage.type_text("Guest Four");
    stage.window.input("Add the new person", |input| input.click("pick-list-add"));
    assert_eq!(stage.calls(TRACK).len(), 1, "the artist waits for the title");

    answer_owed_write(&mut stage, TRACK);

    let calls = stage.calls(TRACK);
    assert_eq!(calls.len(), 2);
    let added = BridgeCreditsEdit::Add { credit: typed("Guest Four") };
    let change = BridgeTrackChange::Artists { edit: added };
    let id = track_row(1).track.id;
    assert_eq!(calls[1].arguments, format!("{FIRST:?}, {id:?}, None, {change:?}"));
    assert!(stage.fills("Hidden Track"));
    assert!(stage.window.paints("Guest Four"));
    stage.finish();
}

const PEOPLE: &str = "edit_candidate_album_people";

#[gpui::test]
async fn a_second_removal_keeps_the_first(_cx: &mut TestAppContext) {
    let credits = [picked("Mara Quill"), picked("Juno Vale"), picked("Tomas Brell")];
    // With no track rows, the release's artist field is the pane's one.
    let mut stage = over(Vec::new()).await;
    answer_album_artists(&mut stage, &credits);
    // Core's answer to each removal is the artists it left.
    let line = stage.window.app.host.line.clone();
    let (candidates, after, left) = (stage.candidates.clone(), line.clone(), credits.clone());
    line.hold(PEOPLE);
    line.change_on_next_write(PEOPLE, move || {
        candidates.album_artists.answer(FIRST.to_vec(), field_of(&left[1..]));
        after.change_on_next_write(PEOPLE, move || {
            candidates.album_artists.answer(FIRST.to_vec(), field_of(&left[2..]));
        });
    });

    stage.window.input("Open the album's artists", |input| input.click("album-artist-field"));
    stage.window.input("Remove the first credit", |input| input.click("people-credit-0-remove"));
    stage.window.input("Remove the second credit", |input| input.click("people-credit-1-remove"));
    assert_eq!(stage.calls(PEOPLE).len(), 1, "the second removal waits for the first");

    answer_owed_write(&mut stage, PEOPLE);

    let calls = stage.calls(PEOPLE);
    assert_eq!(calls.len(), 2);
    let second = BridgeCreditPlace { at: 1, artist: credits[1].artist.clone() };
    let removal = BridgeCreditsEdit::Remove { credit: second };
    assert_eq!(calls[1].arguments, format!("{FIRST:?}, {removal:?}"));
    assert!(stage.window.paints("Tomas Brell"));
    assert!(!stage.window.paints("Mara Quill"));
    assert!(!stage.window.paints("Juno Vale"));
    stage.finish();
}

#[gpui::test]
async fn the_title_being_typed_in_a_removed_track_is_refused(_cx: &mut TestAppContext) {
    let mut unnamed = track_row(2);
    unnamed.track.title = String::new();
    title_typed_in_a_row_that_goes_is_refused(unnamed, vec![track_row(1)]).await;
}

#[gpui::test]
async fn the_title_being_typed_in_a_row_that_takes_other_audio_is_refused(
    _cx: &mut TestAppContext,
) {
    let playing = |file_id: &str| {
        let mut row = track_row(2);
        row.track.title = String::new();
        row.track.file = Some(BridgeAudioFile::Standalone { file_id: file_id.into() });
        row
    };
    let after = vec![track_row(1), playing("track-3.flac")];
    title_typed_in_a_row_that_goes_is_refused(playing("track-2.flac"), after).await;
}

/// Types in the empty title of `typed_in`, the second track, and hands on `after`, the tracks
/// of another write that lack that row. Core gets the text for that row and refuses it.
async fn title_typed_in_a_row_that_goes_is_refused(
    typed_in: BridgeTrackTableRow,
    after: Vec<BridgeTrackTableRow>,
) {
    let mut stage = over(one_side(vec![track_row(1), typed_in.clone()])).await;
    stage.window.input("Focus the unnamed row", |input| input.click("track-title-track-2"));
    stage.type_text("Hidden Track");
    assert!(stage.calls("change_candidate_track").is_empty());
    let gone =
        BridgeError::diagnostic(BridgeErrorCategory::TypedRowGone, "the draft has no such row");
    stage.window.app.host.line.refuse_next("change_candidate_track", gone);

    stage.window.app.counted(import_pane_remove_typed_track(), |_| {
        let sides = one_side(after);
        stage.candidates.tracks.answer(FIRST.to_vec(), Some(BridgeCandidateTracks { sides }));
    });

    let calls = stage.calls("change_candidate_track");
    assert_eq!(calls.len(), 1);
    let (id, file) = (&typed_in.track.id, &typed_in.track.file);
    let change = BridgeTrackChange::Title { title: "Hidden Track".into() };
    assert_eq!(calls[0].arguments, format!("{FIRST:?}, {id:?}, {file:?}, {change:?}"));
    assert_eq!(*stage.errors.borrow(), [ROW_GONE]);
    assert!(!stage.fills("Hidden Track"));
    stage.finish();
}

#[gpui::test]
async fn a_title_being_typed_keeps_its_field_when_a_run_above_goes(_cx: &mut TestAppContext) {
    let above = BridgeTrackTableRun::Sheet { sheet: sheet(false), rows: vec![track_row(1)] };
    let below = track_row(2);
    let runs = vec![above, BridgeTrackTableRun::Track { row: below.clone() }];
    let mut stage = over(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]).await;
    stage.window.input("Focus the second title", |input| input.click("track-title-track-2"));
    stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
    stage.type_text("Hidden Track");

    answer_tracks(&mut stage, one_side(vec![below.clone()]));

    assert!(!stage.fills("Track Title 1"));
    assert_eq!(stage.window.input.focused_aria()["value"], "Hidden Track");
    assert!(stage.calls(TRACK).is_empty());

    stage.window.input("Return", |input| input.visual.simulate_keystrokes("enter"));

    let calls = stage.calls(TRACK);
    assert_eq!(calls.len(), 1);
    let (id, file) = (&below.track.id, &below.track.file);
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

    stage.window.input("Focus the album's year", |input| input.click("album-year"));
    stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
    stage.type_text("2001");
    let mut draft = candidate_summary("Northern Sound", "2001");
    stage.core_stores_next("set_candidate_edit_field", draft.clone());
    let budget = WorkBudget::discrete("Focus the release's year")
        .allow_draws(3, "GPUI draws the press, the release and the draft core stores");
    stage.window.counted(budget, |input| input.click("release-year"));
    stage.window.input("Select it", |input| input.visual.simulate_keystrokes("ctrl-a"));
    stage.type_text("2011");
    draft.metadata_draft.pressing.year = "2011".into();
    stage.core_stores_next("set_candidate_edit_field", draft);
    let budget = WorkBudget::discrete("Leave the field")
        .allow_draws(3, "GPUI draws the press, the release and the draft core stores");
    stage.window.counted(budget, |input| input.click("track-title-track-1"));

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
        assert_eq!(summary.metadata_draft.album_year, "2001");
    });
    stage.finish();
}

#[gpui::test]
async fn auditioning_a_row_plays_its_audio(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;

    stage.window.input("Play the second row", |input| input.click("track-audition-track-2"));

    let played = stage.calls("preview_play");
    assert_eq!(played.len(), 1);
    let BridgeTrackAudition::Preview { audition } = preview("disc.flac", false) else {
        panic!("the row previews its audio");
    };
    assert_eq!(played[0].arguments, format!("{:?}", audition.target));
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
    let mut sides = sheet_sides();
    let BridgeTrackTableRun::Sheet { sheet, .. } = &mut sides[0].runs[0] else {
        panic!("the side is the sheet's");
    };
    sheet.assigned = Some(disc(2));
    answer_tracks(&mut stage, sides);
    assert_eq!(stage.window.popup_value("Side or disc"), "Disc 2");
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
    assert!(stage.fills("Track Title 1"));
    assert!(!stage.fills("Track Title 2"));
    // The Files list shows the sheet, on no side or disc.
    let mut ignored = sheet(true);
    ignored.assigned = None;
    let rows = vec![BridgeMappingFileRow::Sheet { sheet: ignored }];
    stage.window.app.counted(WorkBudget::discrete("Core answers the files"), |_| {
        let files = BridgeCandidateUnplayedFiles { rows };
        stage.candidates.files.answer(FIRST.to_vec(), Some(files));
    });
    assert_eq!(stage.window.popup_value("Side or disc"), "Ignored");
    stage.finish();
}

/// The link of the pressing MusicBrainz calls `key`.
fn pressing_link(key: &str) -> BridgePressingLink {
    let record = BridgeLookupRef { catalog: BridgeLookupCatalog::MusicBrainz, key: key.into() };
    BridgePressingLink { record, partners: Vec::new() }
}

/// Core's read of a draft titled `title`, which `provenance` filled and `link` links, with the
/// rows `tracks`.
fn answer_draft(
    stage: &mut FolderStage,
    title: &str,
    provenance: BridgeMetadataProvenance,
    link: &BridgePressingLink,
    tracks: [&str; 2],
) {
    let mut summary = candidate_summary(title, "1990");
    summary.metadata_provenance = Some(provenance);
    summary.release_link = Some(BridgeReleaseLink::Pressing { link: link.clone() });
    answer_summary(stage, summary);
    let rows = tracks.into_iter().zip(1..).map(|(title, number)| {
        let mut row = track_row(number);
        row.track.title = title.into();
        row
    });
    answer_tracks(stage, one_side(rows.collect()));
}

/// Asserts that the pane shows the draft [`answer_draft`] answered.
fn assert_draft_shown(
    stage: &mut FolderStage,
    title: &str,
    provenance: BridgeMetadataProvenance,
    link: &BridgePressingLink,
    tracks: [&str; 2],
) {
    for text in [title, tracks[0], tracks[1]] {
        assert!(stage.fills(text), "no field shows {text}");
    }
    let (_, summary) = shown_release(stage);
    assert_eq!(summary.metadata_provenance, Some(provenance));
    assert_eq!(summary.release_link, Some(BridgeReleaseLink::Pressing { link: link.clone() }));
}

#[gpui::test]
async fn applying_metadata_sources_writes_both_sources(_cx: &mut TestAppContext) {
    let mut stage = over(one_side(vec![track_row(1)])).await;
    let linked = pressing_link("hr-1040-mb");

    stage
        .window
        .input("Open the Metadata menu", |input| input.click("release-editor-identify-metadata"));
    stage.window.input("Reset to file metadata", |input| input.click("menu-line-0"));
    stage.confirm();
    assert_eq!(stage.calls("read_candidate_file_tags").len(), 1);

    // Reading the tags leaves the link as it was.
    let provenance = BridgeMetadataProvenance::FileMetadata;
    let tracks = ["Tagged One", "Tagged Two"];
    answer_draft(&mut stage, "Tagged Album", provenance.clone(), &linked, tracks);
    assert_draft_shown(&mut stage, "Tagged Album", provenance, &linked, tracks);

    stage.open_find_online("Search", "release-editor-identify-search");
    stage.window.input("Back to identification", |input| input.click("find-online-automatic"));
    stage.pick_a_pressing();
    let picked = pressing_link("hr-1042-mb");
    assert_eq!(stage.calls(PICK).len(), 1);
    assert_eq!(stage.calls(PICK)[0].arguments, format!("{FIRST:?}, {picked:?}"));

    let record = picked.record.clone();
    let provenance = BridgeMetadataProvenance::ExternalRelease { record };
    let tracks = ["Picked One", "Picked Two"];
    answer_draft(&mut stage, "Picked Album", provenance.clone(), &picked, tracks);
    assert_draft_shown(&mut stage, "Picked Album", provenance, &picked, tracks);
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
async fn draft_states_the_failure(_cx: &mut TestAppContext) {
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

/// The pane on Find online over a folder that cannot be imported, listed as `head`.
async fn searching_a_blocked_folder(head: BridgeImportCandidateHead) -> FolderStage {
    let mut stage = FolderStage::open().await;
    stage.select(FIRST);
    let mut reads = Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::FindOnline);
    reads.head = BridgeImportCandidateHead { actionable: false, ..head };
    stage.answer(reads);
    stage
}

#[gpui::test]
async fn find_online_states_the_failure(_cx: &mut TestAppContext) {
    let mut stage = FolderStage::showing_a_draft().await;
    stage.window.app.counted(WorkBudget::discrete("The command fails"), |_| {
        let head = failed_head(BridgeMetadataPresentation::Draft);
        stage.candidates.head.answer(FIRST.to_vec(), Some(head));
    });

    stage.open_find_online("Search", "release-editor-identify-search");

    assert!(stage.window.shows("find-online-back"));
    assert_eq!(times_stated(&mut stage), 1);
    assert!(!stage.window.shows("import-pane-error-details"));
    assert!(stage.window.shows("find-online-failure-details"));
    open_details(&mut stage, "find-online-failure-details");
    stage.finish();
}

#[gpui::test]
async fn blocked_find_online_states_the_failure(_cx: &mut TestAppContext) {
    let head = failed_head(BridgeMetadataPresentation::FindOnline);
    let mut stage = searching_a_blocked_folder(head).await;

    assert_eq!(times_stated(&mut stage), 1);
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
async fn a_failed_read_of_the_run_is_stated(_cx: &mut TestAppContext) {
    let opens_on = BridgeMetadataPresentation::FindOnline;
    let head = Reads::draft(FIRST, "Northern Sound", opens_on).head;
    let mut stage = searching_a_blocked_folder(head).await;

    let failing = read_failure("The read of the run fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_runtime(unreadable()));

    states_the_failed_read(&mut stage, "find-online-runtime-error-details");
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_matches_is_stated(_cx: &mut TestAppContext) {
    let mut stage = searching().await;

    let failing = read_failure("The read of the matches fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_cards(unreadable()));

    states_the_failed_read(&mut stage, "find-online-cards-error-details");
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_search_is_stated(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    stage.window.input("Open Search", |input| input.click("find-online-search"));

    let failing = read_failure("The read of the search fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_search_cards(unreadable()));

    states_the_failed_read(&mut stage, "find-online-search-error-details");
    stage.finish();
}

/// Drags the folder's picture and holds it, past the distance that starts a drag.
pub(super) fn take_the_picture(stage: &mut FolderStage) {
    take_the_tile(stage, "import-image-button-cover.jpg");
}

/// Drags the picture at `id` and holds it, past the distance that starts a drag.
fn take_the_tile(stage: &mut FolderStage, id: &'static str) {
    let taking = WorkBudget::discrete("Drag the picture to the cover")
        .allow_draws(3, "GPUI draws the press, the drag and its preview");
    stage.window.counted(taking, |input| drag_to_the_cover(&mut input.visual, id));
}

/// Lets the picture go over the cover the window shows.
pub(super) fn drop_on_the_cover(stage: &mut FolderStage) {
    let dropping = WorkBudget::discrete("Drop the picture")
        .allow_draws(3, "GPUI draws the move, the release and core's answer");
    stage.window.counted(dropping, |input| component_window::drop_on_the_cover(&mut input.visual));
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
async fn candidate_cover_picks_keep_their_order(_cx: &mut TestAppContext) {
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
    stage.importer.failures.lock().unwrap().push_back(unreadable());
    let line = stage.window.app.host.line.clone();
    line.hold("set_candidate_cover");

    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);
    take_the_tile(&mut stage, "import-image-button-back.jpg");
    drop_on_the_cover(&mut stage);
    assert_eq!(stage.calls("set_candidate_cover").len(), 1, "the second pick waits");
    // Another folder's pick waits for neither.
    stage.select(SECOND);
    stage.answer(Reads::draft(SECOND, "Southern Sound", BridgeMetadataPresentation::Draft));
    take_the_picture(&mut stage);
    drop_on_the_cover(&mut stage);
    let calls = stage.calls("set_candidate_cover");
    assert_eq!(calls.len(), 2);
    assert!(calls[1].arguments.starts_with(&format!("{SECOND:?}")), "{}", calls[1].arguments);
    stage.window.app.counted(WorkBudget::discrete("Core refuses the first cover"), |_| {
        line.release("set_candidate_cover");
    });

    // The refused pick is told, and the second one goes out after it.
    assert_eq!(stage.errors.borrow().len(), 1);
    let calls = stage.calls("set_candidate_cover");
    assert_eq!(calls.len(), 3);
    assert!(calls[2].arguments.contains("back.jpg"), "{}", calls[2].arguments);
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

    stage.open_cover_sheet(BridgeCoverFetch::NotFetched);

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
async fn the_folder_pane_names_its_controls_in_order(_cx: &mut TestAppContext) {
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

/// The tests of Discogs' data notice under the draft's catalog records.
mod discogs {
    use super::*;

    const WORDS: &str = "Data provided by Discogs.";
    const PAGE: &str = "https://www.discogs.com/release/7";

    #[gpui::test]
    async fn the_discogs_notice_opens_the_page_with_the_data(_cx: &mut TestAppContext) {
        let mut stage = FolderStage::showing_a_draft().await;
        assert_eq!(stage.window.times_painted(WORDS), 0);
        let (_, mut summary) = shown_release(&mut stage);
        summary.discogs_page = Some(PAGE.parse().expect("a catalog's page is a web address"));
        stage.candidates.summary.answer(FIRST.to_vec(), Some(summary));
        stage.window.app.settle().unwrap();
        assert_eq!(stage.window.times_painted(WORDS), 1);

        stage.window.input("Open the Discogs page", |input| {
            input.click("release-editor-discogs-data-notice")
        });

        assert_eq!(*stage.opened_pages.borrow(), [PAGE]);
        stage.finish();
    }
}
