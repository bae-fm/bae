use bae_gpui_bae_kit::{BridgeRatingTarget, BridgeStars};

use super::*;

/// Play, Play next, Add to queue, then Rate, whose submenu starts on five stars.
const INTO_RATE: &str = "down down down down right";
/// From five stars past the other ratings to Clear rating.
const TO_CLEAR: &str = "down down down down down";
/// Play, Play next, Add to queue, then Add heart or Remove heart.
const TO_HEART: &str = "down down down down";

fn stars(mine: Option<BridgeStars>) -> BridgeTrackRating {
    BridgeTrackRating::Stars { mine }
}

/// The four tracks with the track `number` rated `rating` and the others rated
/// as `others`.
fn rated(
    number: usize,
    rating: BridgeTrackRating,
    others: BridgeTrackRating,
) -> BridgeAlbumTrackList {
    let mut list = one_side(4, others);
    list.track_groups[0].tracks[number - 1].rating = rating;
    list
}

fn rating_call(track: usize, stars: Option<BridgeStars>) -> String {
    let target = BridgeRatingTarget::Track { id: format!("track-{track}") };
    format!("{target:?}, {stars:?}")
}

fn heart_call(track: usize, hearted: bool) -> String {
    let target = BridgeRatingTarget::Track { id: format!("track-{track}") };
    format!("{target:?}, {hearted}")
}

#[gpui::test]
async fn rating_a_track_shows_its_stars(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, stars(None)), |_| {}).await;
    assert!(!stage.row_labels(1).contains(&"4 of 5 stars".to_owned()));
    stage.open_menu(1);
    stage.window.press_in_menu(&format!("{INTO_RATE} down"), 0);
    assert_eq!(stage.window.calls("set_rating"), [rating_call(1, Some(BridgeStars::Four))]);
    stage.show(
        album_page_press("Show the new rating", 0),
        rated(1, stars(Some(BridgeStars::Four)), stars(None)),
    );
    assert!(stage.row_labels(1).contains(&"4 of 5 stars".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn clearing_a_tracks_rating_takes_its_stars_off(_cx: &mut TestAppContext) {
    let before = rated(2, stars(Some(BridgeStars::Three)), stars(None));
    let mut stage = Stage::open(before, |_| {}).await;
    assert!(stage.row_labels(2).contains(&"3 of 5 stars".to_owned()));
    stage.open_menu(2);
    stage.window.press_in_menu(&format!("{INTO_RATE} {TO_CLEAR}"), 0);
    assert_eq!(stage.window.calls("set_rating"), [rating_call(2, None)]);
    stage.show(album_page_press("Show the cleared rating", 0), one_side(4, stars(None)));
    assert!(!stage.row_labels(2).contains(&"3 of 5 stars".to_owned()));
    stage.finish();
}

/// Choose Add heart or Remove heart in the menu of track `number`, which gives it the heart
/// `hearted`, and read what the window draws at the choice and after each answer of the save
/// in core's order, the page's new tracks before the save returns. The row draws the choice
/// from the click on.
async fn choose_heart(number: usize, hearted: bool) {
    let heart = |hearted| BridgeTrackRating::Heart { hearted };
    let tracks = |hearted| rated(number, heart(hearted), heart(false));
    let mut stage = Stage::open(tracks(!hearted), |_| {}).await;
    let line = stage.window.app.host.line.clone();
    line.hold("set_hearted");
    // The accessibility tree says what the last frame drew, and reading it draws no frame.
    stage.window.input.activate_accessibility();
    stage.open_menu(number);
    assert_eq!(stage.draws_a_heart(), !hearted);

    stage.window.press_in_menu(TO_HEART, 0);
    let mut drawn = vec![stage.draws_a_heart()];
    stage.show(album_page_press("Show the new tracks", 0), tracks(hearted));
    drawn.push(stage.draws_a_heart());
    stage.window.counted(WorkBudget::discrete("Answer the write"), |_| {
        line.release("set_hearted");
    });
    drawn.push(stage.draws_a_heart());

    assert_eq!(drawn, [hearted; 3]);
    assert_eq!(stage.window.calls("set_hearted"), [heart_call(number, hearted)]);
    assert_eq!(stage.row_labels(number).contains(&"Hearted".to_owned()), hearted);
    stage.finish();
}

#[gpui::test]
async fn hearting_a_track_draws_a_heart_once(_cx: &mut TestAppContext) {
    choose_heart(3, true).await;
}

#[gpui::test]
async fn unhearting_a_track_takes_the_heart_off_once(_cx: &mut TestAppContext) {
    choose_heart(4, false).await;
}
