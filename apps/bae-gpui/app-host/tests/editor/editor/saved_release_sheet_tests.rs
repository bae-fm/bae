//! The CUE sheet over a saved release's tracks: the side or disc a person puts it on, and the
//! audio they pick for its FILE line.

use bae_gpui_bae_kit::{
    BridgeDurationClock, BridgeMappingFile, BridgeMappingFileRow, BridgeMappingRole,
    BridgeMediumSide, BridgeSheetBindingOffer, BridgeSheetBound, BridgeSheetGroup,
    BridgeSheetLines, BridgeSheetPlace, BridgeTrackAudition, BridgeTrackSide, BridgeTrackSource,
    BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::{FakeReleaseEdit, FakeReleaseEditSnapshot, ReleaseEditPart};
use gpui::{px, size, TestAppContext};

use super::{
    release_table_fixtures::{one_side, track_row},
    saved_release_stage::{saved, SavedEditor, SAVE},
    sheet_caption_part::{container, disc, offer, one_line_sheet},
};

const REPLACEMENT: (&str, &str) = ("disc-rip.flac", "Disc audio (rip).flac");
/// The sheet's *Ignored* line, under its two discs and their divider.
const IGNORED: &str = "menu-line-3";

/// Two tracks that the sheet of `disc.flac` carves on the release's one side.
fn sides() -> Vec<BridgeTrackTableSide> {
    let options = vec![
        offer("disc.flac", "Disc audio.flac", BridgeSheetBindingOffer::Offered),
        offer(REPLACEMENT.0, REPLACEMENT.1, BridgeSheetBindingOffer::Offered),
    ];
    let sheet = one_line_sheet(container("disc.flac", "Disc audio.flac"), options);
    let rows = [1, 2].map(|number| {
        let mut row = track_row(number);
        let start = BridgeDurationClock { negative: false, hours: None, minutes: 3, seconds: 0 };
        row.source = BridgeTrackSource::SheetSlice { start };
        row
    });
    let runs = vec![BridgeTrackTableRun::Sheet { sheet, rows: rows.into() }];
    vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]
}

fn sheet_of(form: &mut FakeReleaseEditSnapshot) -> &mut BridgeSheetGroup {
    let sides = form.tracks.as_mut().expect("the form has tracks");
    let runs = sides.iter_mut().flat_map(|side| &mut side.runs);
    let sheet = runs.into_iter().find_map(|run| match run {
        BridgeTrackTableRun::Sheet { sheet, .. } => Some(sheet),
        BridgeTrackTableRun::Track { .. } => None,
    });
    sheet.expect("the tracks have a sheet")
}

/// What the form makes of a pick in the sheet's caption. An ignored sheet leaves its audio as one
/// track of its own.
fn picked(
    before: &FakeReleaseEditSnapshot,
    edit: &FakeReleaseEdit,
) -> Result<FakeReleaseEditSnapshot, bae_gpui_bae_kit::BridgeError> {
    let mut after = before.clone();
    after.changed = true;
    after.changed_parts = [ReleaseEditPart::Tracks].into();
    let FakeReleaseEdit::Change(change) = edit else {
        panic!("the caption sends changes alone, not {edit:?}");
    };
    match change {
        ReleaseFormChange::SheetPlace { place: BridgeSheetPlace::On { side }, .. } => {
            sheet_of(&mut after).assigned = Some(disc(side.medium));
        }
        ReleaseFormChange::SheetPlace { place: BridgeSheetPlace::Ignored, .. } => {
            let mut sheet = sheet_of(&mut after).clone();
            sheet.assigned = None;
            let mut audio = track_row(1);
            audio.track.title = "Disc audio".into();
            // A track that the save adds has no audio in the library to play.
            audio.audition = BridgeTrackAudition::Unsaved;
            let mut sides = one_side(vec![audio]);
            sides[0].runs.insert(0, BridgeTrackTableRun::Sheet { sheet, rows: Vec::new() });
            after.tracks = Some(sides);
            // The save measures the release's audio and reads no other file.
            after.files_to_read = Some(Vec::new());
            after.changed_parts.insert(ReleaseEditPart::FilesToRead);
        }
        ReleaseFormChange::SheetFile { audio_file_id: Some(file), .. } => {
            assert_eq!(file, REPLACEMENT.0);
            let sheet = sheet_of(&mut after);
            let audio = container(REPLACEMENT.0, REPLACEMENT.1);
            let BridgeSheetLines::One { line } = &mut sheet.bound_audio else {
                panic!("the sheet has one FILE line");
            };
            line.bound = Some(audio.clone());
            sheet.bound = BridgeSheetBound::Describes { container: audio };
            after.files_to_read = Some(vec![REPLACEMENT.1.into()]);
            after.changed_parts.insert(ReleaseEditPart::FilesToRead);
            // The file that the sheet no longer plays is one of the release's other files.
            let file = BridgeMappingFile {
                file_id: "disc.flac".into(),
                name: "Disc audio.flac".into(),
                size: 4_000,
                audition: None,
                role: BridgeMappingRole::Audio,
            };
            after.files = Some(vec![BridgeMappingFileRow::File { file }]);
            after.changed_parts.insert(ReleaseEditPart::Files);
        }
        other => panic!("the caption takes a side or a file, not {other:?}"),
    }
    Ok(after)
}

async fn open() -> SavedEditor {
    let mut editor = SavedEditor::open(saved(sides()), picked).await;
    // Tall enough that the table below the card draws.
    editor.window.input.resize(size(px(1200.), px(1600.)));
    editor.window.app.settle().unwrap();
    editor
}

impl SavedEditor {
    /// Open the pop-up `id` and pick its line `line`, whose change `answers` draws show.
    fn pick_line(&mut self, id: &'static str, line: &'static str, answers: usize) {
        self.press_answering("Open the pop-up", id, 1);
        self.press_answering("Pick the line", line, answers);
    }
}

fn place(place: BridgeSheetPlace) -> String {
    let change = ReleaseFormChange::SheetPlace { sheet_file_id: "disc.cue".into(), place };
    format!("{change:?}")
}

fn on_disc(medium: u32) -> String {
    place(BridgeSheetPlace::On { side: BridgeMediumSide { medium, side: 1 } })
}

/// The side menu's help tag says what it sets. A file menu's help tag is the file it reads as its
/// value, so it has no description.
#[gpui::test]
async fn a_sheets_menus_describe_what_their_values_leave_out(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.window.input.activate_accessibility();
    editor.window.app.settle().unwrap();
    let side = editor.window.input.accessible_node("ComboBox", "Side or disc");
    assert_eq!(
        side["aria"]["description"],
        "Which side or disc of the release this sheet’s entries are on",
        "{side}"
    );
    let read = editor.window.input.read_aria();
    let files: Vec<_> = read.iter().filter(|node| node["label"] == "Audio file").collect();
    assert!(!files.is_empty(), "{read:#?}");
    assert!(files.iter().all(|file| file["description"].is_null()), "{files:#?}");
    editor.finish();
}

#[gpui::test]
async fn side_picked_for_a_sheet_shows_in_the_draft(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_line("sheet-place-disc.cue", "menu-line-1", 2);
    assert_eq!(editor.calls("release_edit.change"), [on_disc(2)]);
    assert_eq!(editor.window.popup_value("Side or disc"), "Disc 2");
    editor.finish();
}

#[gpui::test]
async fn ignored_and_side_picks_reach_the_form(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_line("sheet-place-disc.cue", IGNORED, 2);
    editor.pick_line("sheet-place-disc.cue", "menu-line-0", 2);
    assert_eq!(editor.calls("release_edit.change"), [place(BridgeSheetPlace::Ignored), on_disc(1)]);
    editor.finish();
}

#[gpui::test]
async fn ignores_cue_sheet(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_line("sheet-place-disc.cue", IGNORED, 2);
    assert_eq!(editor.calls("release_edit.change"), [place(BridgeSheetPlace::Ignored)]);
    assert_eq!(editor.window.popup_value("Side or disc"), "Ignored");
    assert!(editor.field_reads("Disc audio"));
    assert!(!editor.window.shows("track-audition-track-1"));
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

#[gpui::test]
async fn file_picked_for_a_sheet_shows_in_the_draft(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_line("sheet-audio-disc.cue", "menu-line-1", 4);
    assert_eq!(editor.window.popup_value("Audio file"), REPLACEMENT.1);
    assert!(editor.paints("Disc audio.flac"));

    // A save that reads the picked audio names it.
    editor.window.app.host.line.hold("save_release_edit");
    editor.press_answering("Save", SAVE, 1);
    assert!(editor.paints("Reading Disc audio (rip).flac"));
    editor.window.app.host.line.release("save_release_edit");
    editor.window.app.settle().unwrap();
    editor.finish();
}

/// A save that measures the release's audio and reads no file, as one of an ignored sheet does,
/// shows its ring and no line.
#[gpui::test]
async fn a_save_that_reads_no_file_shows_its_ring(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_line("sheet-place-disc.cue", IGNORED, 2);
    assert_eq!(editor.spinners(), 0);
    editor.window.app.host.line.hold("save_release_edit");
    editor.press_answering("Save", SAVE, 1);
    assert_eq!(editor.spinners(), 1);
    assert!(!editor.paints("Reading"));
    editor.window.app.host.line.release("save_release_edit");
    editor.window.app.settle().unwrap();
    editor.finish();
}
