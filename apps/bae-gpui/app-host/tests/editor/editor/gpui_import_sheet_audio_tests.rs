//! The audio that the FILE lines of a found folder's CUE sheet play from, over a fake core.

use bae_gpui_bae_kit::{
    BridgeDurationClock, BridgeSheetBindingOffer, BridgeSheetBound, BridgeSheetGroup,
    BridgeSheetLine, BridgeSheetLineChoices, BridgeSheetLineId, BridgeSheetLineOptions,
    BridgeSheetLines, BridgeTrackSide, BridgeTrackSource, BridgeTrackTableRow, BridgeTrackTableRun,
    BridgeTrackTableSide,
};
use bae_gpui_work_budgets::{read_failure, WorkBudget};
use gpui::TestAppContext;

use super::{
    gpui_import_folder_tests::{answer_tracks, over, unreadable},
    import_folder_stage::{FolderStage, FIRST},
    release_table_fixtures::{one_side, preview, track_row},
    sheet_caption_part::{container, offer, one_line_sheet},
};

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

/// Opens the pop-up of the FILE line of [`sheet_sides`]' sheet.
fn open_the_audio_pop_up(stage: &mut FolderStage) {
    stage.window.input("Open the audio choices", |input| input.click("sheet-audio-disc.cue"));
}

/// The pop-up of a FILE line reads what the line can play from as it opens, says that it is
/// reading until core answers, and ends the read as it closes.
#[gpui::test]
async fn the_audio_pop_up_reads_its_choices_as_it_opens(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    assert!(stage.calls("subscribe_sheet_line_choices").is_empty(), "the pane reads no choices");

    open_the_audio_pop_up(&mut stage);
    assert_eq!(stage.calls("subscribe_sheet_line_choices").len(), 1);
    assert!(stage.window.paints("Reading…"));
    answer_sheet_line(&mut stage);
    assert!(!stage.window.paints("Reading…"));
    assert!(stage.window.paints("Describes nothing"));
    stage.window.input("Escape", |input| input.visual.simulate_keystrokes("escape"));

    // A read that ended answers no second menu, so this one opens its own.
    open_the_audio_pop_up(&mut stage);
    assert_eq!(stage.calls("subscribe_sheet_line_choices").len(), 2);
    stage.finish();
}

#[gpui::test]
async fn the_audio_pop_up_says_that_its_read_failed(_cx: &mut TestAppContext) {
    let mut stage = over(sheet_sides()).await;
    open_the_audio_pop_up(&mut stage);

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
