//! The sheet caption's audio assignments: which lines are listed, and where a bound one is
//! changed. Core splits the lines into the bound and the unbound.

use bae_gpui_bae_kit::{
    BridgeSheetBindingOffer, BridgeSheetBound, BridgeSheetGroup, BridgeSheetLine,
    BridgeSheetLineChoices, BridgeSheetLines,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use gpui::TestAppContext;

use super::sheet_caption_part::{
    combo_boxes, container, disc, menu_budget, menu_lines, offer, open, submenus,
};

fn unchanged(_: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    panic!("no test changes the sheet, not {change:?}");
}

/// The sheet's two lines: the first bound, the second bound only when `second_assigned`.
fn assignment_references(second_assigned: bool) -> [BridgeSheetLine; 2] {
    [
        BridgeSheetLine {
            file_reference: "First.wav".into(),
            bound: Some(container("First.flac", "First.flac")),
            choices: BridgeSheetLineChoices::Listed {
                options: vec![
                    offer("First.flac", "First.flac", BridgeSheetBindingOffer::Offered),
                    offer("Replacement.flac", "Replacement.flac", BridgeSheetBindingOffer::Offered),
                    offer(
                        "Wrong.mp3",
                        "Wrong.mp3",
                        BridgeSheetBindingOffer::RefusedCodec { codec: "MP3".into() },
                    ),
                    offer("Short.flac", "Short.flac", BridgeSheetBindingOffer::RefusedTiming),
                ],
            },
        },
        BridgeSheetLine {
            file_reference: "Second.wav".into(),
            bound: second_assigned.then(|| container("Second.flac", "Second.flac")),
            choices: BridgeSheetLineChoices::Listed {
                options: vec![offer(
                    "Second.flac",
                    "Second.flac",
                    BridgeSheetBindingOffer::Offered,
                )],
            },
        },
    ]
}

fn assignment_sheet(second_assigned: bool) -> BridgeSheetGroup {
    let [first, second] = assignment_references(second_assigned);
    let (bound, bound_audio, unbound_references) = if second_assigned {
        let references = vec![first, second];
        (
            BridgeSheetBound::DescribesFiles { audio_file_count: 2 },
            BridgeSheetLines::Several { lines: references },
            BridgeSheetLines::None,
        )
    } else {
        (
            BridgeSheetBound::Unresolved { requested: vec!["Second.wav".into()] },
            BridgeSheetLines::One { line: first },
            BridgeSheetLines::One { line: second },
        )
    };
    BridgeSheetGroup {
        sheet_id: "Collection.cue".into(),
        name: "Collection.cue".into(),
        bound,
        bound_audio,
        unbound_references,
        assigned: second_assigned.then(|| disc(1)),
        side_choices: if second_assigned { vec![disc(1)] } else { Vec::new() },
    }
}

#[gpui::test]
async fn partial_cue_assignments(_cx: &mut TestAppContext) {
    let mut fixture = open(assignment_sheet(false), unchanged).await;
    fixture.counted(menu_budget("Open the missing line's menu"), |window| {
        window.click("sheet-unbound-Collection.cue")
    });
    let words = fixture.input.painted_words();
    assert!(words.iter().any(|word| word == "Second.flac"), "{words:?}");
    assert!(words.iter().all(|word| word != "First.flac"), "{words:?}");
    fixture.finish();

    let mut read = open(assignment_sheet(false), unchanged).await;
    read.input.activate_accessibility();
    read.app.settle().unwrap();
    // The place pop-up, the summary, then the missing line.
    assert_eq!(combo_boxes(&mut read), ["Side or disc", "Audio file", "Audio file"]);
    read.counted(menu_budget("Open the missing line's menu"), |window| {
        window.click("sheet-unbound-Collection.cue")
    });
    assert_eq!(
        menu_lines(&mut read),
        [("Second.flac".to_owned(), false), ("Describes nothing".to_owned(), true)]
    );
    read.finish();
}

/// With every line bound, the summary's menu has a submenu per line, each holding only that
/// line's choices.
#[gpui::test]
async fn bound_references_have_their_own_submenus(_cx: &mut TestAppContext) {
    let mut fixture = open(assignment_sheet(true), unchanged).await;
    fixture.input.activate_accessibility();
    fixture.app.settle().unwrap();
    fixture.counted(menu_budget("Open the summary's menu"), |window| {
        window.click("sheet-audio-Collection.cue")
    });
    assert_eq!(
        submenus(&mut fixture),
        ["First.wav \u{2192} First.flac", "Second.wav \u{2192} Second.flac"]
    );

    fixture.counted(menu_budget("Highlight the first line"), |window| window.shortcut("down"));
    fixture.counted(menu_budget("Open its choices"), |window| window.shortcut("right"));
    let wrong = "Wrong.mp3: MP3 audio cannot be split by a sheet";
    let short = "Short.flac: The sheet\u{2019}s track times fall outside this audio";
    let first = [
        ("First.flac", true),
        ("Replacement.flac", false),
        (wrong, false),
        (short, false),
        ("Describes nothing", false),
    ];
    assert_eq!(menu_lines(&mut fixture), first.map(|(line, on)| (line.to_owned(), on)));

    fixture.counted(menu_budget("Close its choices"), |window| window.shortcut("left"));
    fixture.counted(menu_budget("Highlight the second line"), |window| window.shortcut("down"));
    fixture.counted(menu_budget("Open its choices"), |window| window.shortcut("right"));
    let second = [("Second.flac", true), ("Describes nothing", false)];
    assert_eq!(menu_lines(&mut fixture), second.map(|(line, on)| (line.to_owned(), on)));
    fixture.finish();
}

/// A sheet whose every line is bound has nothing left to do, so no line is listed: the summary
/// states the count, and its menu is where a binding is changed, whether or not the choices
/// have loaded.
mod bound_cue_references_are_not_listed {
    use super::*;

    fn sheet(has_offers: bool) -> BridgeSheetGroup {
        let references = ["First", "Second"].map(|name| {
            let file = format!("{name}.flac");
            let offered = offer(&file, &file, BridgeSheetBindingOffer::Offered);
            BridgeSheetLine {
                file_reference: format!("{name}.wav"),
                bound: Some(container(&file, &file)),
                choices: BridgeSheetLineChoices::Listed {
                    options: if has_offers { vec![offered] } else { Vec::new() },
                },
            }
        });
        BridgeSheetGroup {
            sheet_id: "Collection.cue".into(),
            name: "Collection.cue".into(),
            bound: BridgeSheetBound::DescribesFiles { audio_file_count: 2 },
            bound_audio: BridgeSheetLines::Several { lines: references.into() },
            unbound_references: BridgeSheetLines::None,
            assigned: Some(disc(1)),
            side_choices: vec![disc(1)],
        }
    }

    async fn check(has_offers: bool) {
        let mut fixture = open(sheet(has_offers), unchanged).await;
        fixture.input.activate_accessibility();
        fixture.app.settle().unwrap();
        // The place pop-up, then the summary.
        assert_eq!(combo_boxes(&mut fixture), ["Side or disc", "Audio file"]);
        fixture.counted(menu_budget("Open the summary's menu"), |window| {
            window.click("sheet-audio-Collection.cue")
        });
        assert_eq!(submenus(&mut fixture).len(), 2);
        fixture.finish();
    }

    #[gpui::test]
    async fn with_offers(_cx: &mut TestAppContext) {
        check(true).await;
    }

    #[gpui::test]
    async fn without_offers(_cx: &mut TestAppContext) {
        check(false).await;
    }
}
