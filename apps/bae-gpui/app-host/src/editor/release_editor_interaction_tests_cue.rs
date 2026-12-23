//! The release editor's CUE sheet caption: the side or disc a person puts the sheet on, and the
//! audio they pick for its FILE line.

use bae_gpui_bae_kit::{
    BridgeMediumSide, BridgeSheetBindingOffer, BridgeSheetBindingOption, BridgeSheetBound,
    BridgeSheetBoundAudio, BridgeSheetGroup, BridgeSheetPlace,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use gpui::TestAppContext;

use super::{
    host::EditorHost,
    sheet_caption_part::{
        changes, container, disc, menu_budget, offer, one_line_sheet, open, set_sheet, sheet_of,
        Caption,
    },
};
use crate::component_window::ComponentWindow;

const REPLACEMENT: (&str, &str) = ("disc-rip.flac", "Disc audio (rip).flac");

/// The sheet of one FILE line that plays `disc.flac`, offering it, the rip and `more`.
fn cue(more: Option<BridgeSheetBindingOption>) -> BridgeSheetGroup {
    let mut options = vec![
        offer("disc.flac", "Disc audio.flac", BridgeSheetBindingOffer::Offered),
        offer(REPLACEMENT.0, REPLACEMENT.1, BridgeSheetBindingOffer::Offered),
    ];
    options.extend(more);
    one_line_sheet(container("disc.flac", "Disc audio.flac"), options)
}

fn change(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    let mut sheet = sheet_of(form);
    match change {
        ReleaseFormChange::SheetPlace { place: BridgeSheetPlace::On { side }, .. } => {
            sheet.assigned = Some(disc(side.medium));
        }
        ReleaseFormChange::SheetFile { audio_file_id: Some(file), .. } => {
            assert_eq!(file, REPLACEMENT.0);
            let audio = container(REPLACEMENT.0, REPLACEMENT.1);
            let BridgeSheetBoundAudio::One { reference } = &mut sheet.bound_audio else {
                panic!("the sheet has one FILE line");
            };
            reference.bound = Some(audio.clone());
            sheet.bound = BridgeSheetBound::Describes { container: audio };
        }
        other => panic!("the sheet takes a side or a file, not {other:?}"),
    }
    set_sheet(form, sheet);
}

/// What the window's pop-up named `name` shows.
fn value(fixture: &mut ComponentWindow<EditorHost<Caption>>, name: &str) -> String {
    fixture.input.activate_accessibility();
    fixture.app.settle().unwrap();
    let node = fixture.input.accessible_node("ComboBox", name);
    node["aria"]["value"].as_str().expect("a pop-up has a value").to_owned()
}

fn shows(fixture: &mut ComponentWindow<EditorHost<Caption>>, words: &str) -> bool {
    fixture.input.painted_words().iter().any(|word| word == words)
}

#[gpui::test]
async fn moves_cue_sheet(_cx: &mut TestAppContext) {
    let mut fixture = open(cue(None), change).await;
    assert!(shows(&mut fixture, "Disc 1"));

    fixture.counted(menu_budget("Open the sides and discs"), |window| {
        window.click("sheet-place-disc.cue")
    });
    fixture.counted(menu_budget("Pick Disc 2"), |window| window.click("menu-line-1"));

    let side = BridgeMediumSide { medium: 2, side: 1 };
    let sent = ReleaseFormChange::SheetPlace {
        sheet_file_id: "disc.cue".into(),
        place: BridgeSheetPlace::On { side },
    };
    assert_eq!(changes(&fixture), [format!("{sent:?}")]);
    assert!(shows(&mut fixture, "Disc audio.cue"));
    assert_eq!(value(&mut fixture, "Side or disc"), "Disc 2");
    fixture.finish();
}

#[gpui::test]
async fn changes_cue_audio_file(_cx: &mut TestAppContext) {
    let mut fixture = open(cue(None), change).await;

    fixture.counted(menu_budget("Open the audio choices"), |window| {
        window.click("sheet-audio-disc.cue")
    });
    fixture.counted(menu_budget("Pick the rip"), |window| window.click("menu-line-1"));

    let sent = ReleaseFormChange::SheetFile {
        sheet_file_id: "disc.cue".into(),
        file_reference: "Disc audio.wav".into(),
        audio_file_id: Some(REPLACEMENT.0.into()),
    };
    assert_eq!(changes(&fixture), [format!("{sent:?}")]);
    assert!(shows(&mut fixture, "Disc audio.cue"));
    assert!(shows(&mut fixture, REPLACEMENT.1));
    assert_eq!(value(&mut fixture, "Audio file"), REPLACEMENT.1);
    fixture.finish();
}

#[gpui::test]
async fn refuses_short_cue_audio_file(_cx: &mut TestAppContext) {
    let short = offer("short.flac", "Short clip.flac", BridgeSheetBindingOffer::RefusedTiming);
    let mut fixture = open(cue(Some(short)), change).await;

    fixture.counted(menu_budget("Open the audio choices"), |window| {
        window.click("sheet-audio-disc.cue")
    });
    let reason = "Short clip.flac: The sheet\u{2019}s track times fall outside this audio";
    assert!(shows(&mut fixture, reason));
    fixture.counted(menu_budget("Click the refused file"), |window| window.click("menu-line-2"));

    // A refused line is listed dimmed: the click sends nothing and leaves the menu open.
    assert!(changes(&fixture).is_empty());
    assert!(shows(&mut fixture, reason));
    assert!(shows(&mut fixture, "Disc audio.flac"));
    assert_eq!(value(&mut fixture, "Audio file"), "Disc audio.flac");
    fixture.finish();
}
