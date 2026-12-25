use bae_gpui_bae_kit::{bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::FakeAnswers;
use bae_gpui_services::app_error_alert::AppAlert;

use super::*;
use crate::{
    test_strings::english,
    track_actions::{credits, playlists},
};

#[gpui::test]
async fn credits_shows_the_tracks_credits(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |library| {
        let mut answers = FakeAnswers::default();
        answers.set("track-1".into(), vec![Ok(Some(credits(1, "Juno Vale")))]);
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
    assert_eq!(stage.window.calls("subscribe_track_credits.set_id"), [r#""track-1""#]);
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
    assert_eq!(stage.window.calls("save_track_suggested_name"), ["track-2"]);
    assert!(stage.window.shows("save-continue"));
    stage.window.input("Cancel the save", |window| window.shortcut("escape"));
    stage.finish();
}

#[gpui::test]
async fn playlist_read_details_shows_the_cause(_cx: &mut TestAppContext) {
    let failure = BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "Test read failure".into(),
    };
    let cause = failure.display_error(&english()).expect("a failed read has a line").line;
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |library| {
        playlists(library);
        library.playlists.add_targets_failure = Some(failure);
    })
    .await;
    stage.open_menu(2);
    // Play, Play next, Add to queue, then Add to playlist, whose submenu has a note that
    // takes no choice and then Details….
    stage.window.press_in_menu("down down down down right", 0);
    let id = stage.window.window.window_id();
    let (title, line, detail) = stage.window.app.cx.read(|cx| {
        let alert = stage.alert.read(cx).shown(id).expect("Details… shows an alert");
        let AppAlert::Error { error, title, .. } = &alert.alert else {
            panic!("the alert asks a question")
        };
        (title.clone(), error.line.clone(), error.detail.clone())
    });
    assert_eq!(title.as_deref(), Some("Could not read your library"));
    assert_eq!(line, cause);
    assert_eq!(detail.as_deref(), Some("Test read failure"));
    stage.finish();
}
