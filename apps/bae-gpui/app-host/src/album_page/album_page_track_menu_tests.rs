use bae_gpui_bae_kit::{
    BridgeCreditRole, BridgeCreditsSection, BridgeDetailsCredit, BridgeNameLink, BridgePersonLink,
    BridgeTermLabel, BridgeTrackCredits,
};
use bae_gpui_fake_core::FakeAnswers;

use super::*;

fn credits() -> BridgeTrackCredits {
    BridgeTrackCredits {
        track_id: "track-1".into(),
        title: "Track Title 1".into(),
        position_text: "1".into(),
        sections: vec![BridgeCreditsSection::Musicians {
            credits: vec![BridgeDetailsCredit {
                role: BridgeCreditRole {
                    role: BridgeTermLabel::Verbatim { text: "Piano".into() },
                    qualifiers: Vec::new(),
                },
                people: vec![BridgeNameLink {
                    name: "Juno Vale".into(),
                    link: BridgePersonLink::Artist { id: "artist-1".into() },
                    picture: None,
                }],
                picture: None,
                tracks: None,
            }],
        }],
    }
}

#[gpui::test]
async fn credits_shows_the_tracks_credits(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |library| {
        let mut answers = FakeAnswers::default();
        answers.set("track-1".into(), vec![Ok(Some(credits()))]);
        library.albums.credits = Arc::new(answers);
    })
    .await;
    stage.open_menu(1);
    // Play, Play next, Add to queue, a divider, Credits.
    stage.press_line("menu-line-4", 1);
    let words = stage.window.input.painted_words();
    for text in ["Track Title 1", "Track 1", "Juno Vale"] {
        assert!(words.iter().any(|word| word == text), "{text} is not in {words:?}");
    }
    assert_eq!(stage.calls("subscribe_track_credits.set_id"), [r#""track-1""#]);
    stage.window.input("Close the popover", |window| window.shortcut("escape"));
    stage.finish();
}

#[gpui::test]
async fn save_as_opens_the_save_panel(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |library| {
        library.album_writes.suggested_name = Some(Ok("Track Title 2".into()));
    })
    .await;
    stage.open_menu(2);
    // Play, Play next, Add to queue, a divider, Credits, Save as….
    let budget = WorkBudget::discrete("Choose Save as")
        .allow_draws(4, "GPUI draws the press, the release, the sheet and its focused button");
    stage.window.counted(budget, |window| window.click("menu-line-5"));
    assert_eq!(stage.calls("save_track_suggested_name"), ["track-2"]);
    assert!(stage.shows("save-continue"));
    stage.window.input("Cancel the save", |window| window.shortcut("escape"));
    stage.finish();
}
