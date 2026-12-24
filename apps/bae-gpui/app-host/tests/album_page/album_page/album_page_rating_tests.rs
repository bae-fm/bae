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

#[gpui::test]
async fn hearting_a_track_shows_a_heart(_cx: &mut TestAppContext) {
    let heart = |hearted| BridgeTrackRating::Heart { hearted };
    let mut stage = Stage::open(one_side(4, heart(false)), |_| {}).await;
    stage.open_menu(3);
    stage.window.press_in_menu(TO_HEART, 2);
    assert_eq!(stage.window.calls("set_hearted"), [heart_call(3, true)]);
    stage.show(album_page_press("Show the heart", 0), rated(3, heart(true), heart(false)));
    assert!(stage.row_labels(3).contains(&"Hearted".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn unhearting_a_track_takes_the_heart_off(_cx: &mut TestAppContext) {
    let heart = |hearted| BridgeTrackRating::Heart { hearted };
    let mut stage = Stage::open(rated(4, heart(true), heart(false)), |_| {}).await;
    assert!(stage.row_labels(4).contains(&"Hearted".to_owned()));
    stage.open_menu(4);
    stage.window.press_in_menu(TO_HEART, 2);
    assert_eq!(stage.window.calls("set_hearted"), [heart_call(4, false)]);
    stage.show(album_page_press("Show no heart", 0), one_side(4, heart(false)));
    assert!(!stage.row_labels(4).contains(&"Hearted".to_owned()));
    stage.finish();
}
