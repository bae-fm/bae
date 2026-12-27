//! Discogs' data notice under the caption of the lightbox's picture.

use bae_gpui_bae_kit::bridge_discogs_data_notice;
use gpui::TestAppContext;

use super::{Stage, DISCOGS_PAGE, PAIR};

#[gpui::test]
async fn the_discogs_notice_opens_the_page_with_the_picture(_cx: &mut TestAppContext) {
    let mut stage = Stage::open_from_discogs(PAIR, &["front"]).await;
    stage.input("Press the Discogs data notice", 2, "GPUI handles the press", |window| {
        window.click("lightbox-discogs-data-notice");
    });
    assert_eq!(stage.opened_pages(), [DISCOGS_PAGE]);
    assert_eq!(stage.told().1, 0, "the notice is not a click beside the picture");
    assert!(stage.open_now());
    stage.finish();
}

#[gpui::test]
async fn the_notice_follows_the_shown_picture(_cx: &mut TestAppContext) {
    let mut stage = Stage::open_from_discogs(PAIR, &["front"]).await;
    assert!(stage.texts().contains(&bridge_discogs_data_notice()));
    let picture = stage.layer.component.input.visual.debug_bounds("lightbox-drawn");
    stage.input("Press Next beside the Discogs notice", 3, "the next picture", |window| {
        window.click("lightbox-next");
    });
    assert!(!stage.has("lightbox-discogs-data-notice"));
    assert!(!stage.texts().contains(&bridge_discogs_data_notice()));
    let next = stage.layer.component.input.visual.debug_bounds("lightbox-drawn");
    assert_eq!(next, picture, "the line stays, so the picture keeps its size and place");
    stage.finish();
}

#[gpui::test]
async fn the_lightbox_takes_back_the_keys_of_a_discogs_notice_that_leaves(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::open_from_discogs(PAIR, &["front"]).await;
    stage.input("Press the notice that leaves", 2, "GPUI handles the press", |window| {
        window.click("lightbox-discogs-data-notice");
    });
    stage.input("Press Right from the notice", 3, "the next picture", |window| {
        window.shortcut("right");
    });
    assert_eq!(stage.told().0, "back");
    stage.input("Press Escape after the notice left", 2, "the lightbox leaving", |window| {
        window.shortcut("escape");
    });
    assert_eq!(stage.told().1, 1);
    stage.finish();
}
