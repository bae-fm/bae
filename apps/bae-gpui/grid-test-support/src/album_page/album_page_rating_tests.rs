//! Rating an album, or giving it a heart, from its page.

use bae_gpui_bae_kit::{
    BridgeAlbumRating, BridgeError, BridgeErrorCategory, BridgeRatingTarget, BridgeStars,
};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_work_budgets::{album_page_in_grid, album_page_press};
use gpui::TestAppContext;

use super::stage::{page, PageStage};
use crate::grid_fixture::{Albums, GridFixture};

/// Shuffle, Play next, Add to queue, then Rate, whose submenu starts on five stars.
const INTO_RATE: &str = "down down down down right";
/// From five stars past the other ratings to Clear rating.
const TO_CLEAR: &str = "down down down down down";
/// Shuffle, Play next, Add to queue, then Add heart or Remove heart.
const TO_HEART: &str = "down down down down";

/// The page of album 4, rated `rating`.
fn rated(rating: BridgeAlbumRating) -> AlbumDetail {
    let mut rated = page(4, &["release-4"], "release-4");
    rated.head.rating = rating;
    rated
}

fn stars(mine: Option<BridgeStars>) -> BridgeAlbumRating {
    BridgeAlbumRating::Stars { mine, raters: None }
}

fn heart(hearted: bool) -> BridgeAlbumRating {
    BridgeAlbumRating::Heart { hearted, hearters: None }
}

/// Choose `keys` in the options of the page rated `before`, which calls `set_rating` with
/// the album and `argument`, then show it rated `after`. Before the choice, the page shows
/// the stars `label` if `shown`.
async fn choose_rating(
    before: BridgeAlbumRating,
    (label, shown): (&str, bool),
    keys: &str,
    argument: &str,
    after: BridgeAlbumRating,
) -> PageStage {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &rated(before));
    let labels = stage.labels();
    assert_eq!(labels.iter().any(|painted| painted == label), shown, "{labels:?}");
    stage.open_options();
    stage.walk_menu(keys);
    stage.within(album_page_press("Choose the rating", 0), |stage| {
        stage.grid.window.shortcut("enter");
        stage.grid.settle();
    });
    let target = BridgeRatingTarget::Album { id: "album-4".into() };
    assert_eq!(stage.calls("set_rating"), [format!("{target:?}, {argument}")]);
    stage.within(album_page_press("Show the new rating", 1), |stage| {
        stage.answer_page(&rated(after));
    });
    stage
}

#[gpui::test]
async fn rating_the_album_shows_its_stars(_cx: &mut TestAppContext) {
    let four = Some(BridgeStars::Four);
    let keys = format!("{INTO_RATE} down");
    let after = stars(four);
    let unshown = ("4 of 5 stars", false);
    let mut stage = choose_rating(stars(None), unshown, &keys, &format!("{four:?}"), after).await;

    let labels = stage.labels();
    assert!(labels.iter().any(|label| label == "4 of 5 stars"), "{labels:?}");
    stage.finish();
}

#[gpui::test]
async fn clearing_the_albums_rating_takes_its_stars_off(_cx: &mut TestAppContext) {
    let keys = format!("{INTO_RATE} {TO_CLEAR}");
    let before = stars(Some(BridgeStars::Three));
    let shown = ("3 of 5 stars", true);
    let mut stage = choose_rating(before, shown, &keys, "None", stars(None)).await;

    let labels = stage.labels();
    assert!(!labels.iter().any(|label| label == "3 of 5 stars"), "{labels:?}");
    stage.finish();
}

/// Whether the page's last frame drew a heart. The accessibility tree says what that frame
/// drew, and reading it draws no frame.
fn draws_heart(grid: &mut GridFixture) -> bool {
    grid.window.read_aria().iter().any(|aria| aria["label"] == "Hearted")
}

/// Choose Add heart or Remove heart, which gives the album the heart `hearted`, and hand on
/// each answer of the save in core's order, the album's new head before the save returns.
/// The header draws the choice from the click on.
async fn choose_heart(hearted: bool) {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &rated(heart(!hearted)));
    stage.grid.window.activate_accessibility();
    stage.grid.settle();
    assert_eq!(draws_heart(&mut stage.grid), !hearted, "before the choice");
    stage.open_options();
    stage.walk_menu(TO_HEART);
    stage.save_hearts_as(&rated(heart(hearted)));
    let mut drawn = Vec::new();
    stage.within(album_page_press("Choose the heart", 1), |stage| {
        stage.grid.window.shortcut("enter");
        drawn = stage.grid.answer_reading_each(draws_heart);
        stage.grid.settle();
    });

    assert!(drawn.iter().all(|shown| *shown == hearted), "{drawn:?}");
    let target = BridgeRatingTarget::Album { id: "album-4".into() };
    assert_eq!(stage.calls("set_hearted"), [format!("{target:?}, {hearted}")]);
    stage.finish();
}

#[gpui::test]
async fn hearting_the_album_draws_a_heart_once(_cx: &mut TestAppContext) {
    choose_heart(true).await;
}

#[gpui::test]
async fn unhearting_the_album_takes_the_heart_off_once(_cx: &mut TestAppContext) {
    choose_heart(false).await;
}

#[gpui::test]
async fn failing_a_heart_after_the_page_closed(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |library| {
        let refusal =
            BridgeError::diagnostic(BridgeErrorCategory::Database, "the heart was refused");
        library.album_writes.write = Some(Err(refusal));
    })
    .await;
    stage.open_page(4, &rated(heart(false)));
    stage.grid.line.hold("set_hearted");
    stage.open_options();
    stage.walk_menu(TO_HEART);
    stage.within(album_page_press("Choose the rating", 0), |stage| {
        stage.grid.window.shortcut("enter");
        stage.grid.settle();
    });
    stage.within(album_page_in_grid("Close the page", 0), |stage| {
        stage.grid.click("album-panel-close");
    });
    assert_eq!(stage.alert_line(), None);

    stage.within(album_page_press("Show why the heart failed", 1), |stage| {
        stage.grid.line.release("set_hearted");
        stage.grid.settle();
    });

    let line = stage.alert_line();
    assert!(line.is_some(), "no alert says why the heart failed");
    stage.finish();
}
