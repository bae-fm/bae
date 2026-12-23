//! A detail closes on the spring however it closes, and takes no input while it
//! does.

use gpui::{px, TestAppContext};

use crate::grid_fixture::{
    press_budget, spring_closing_budget, Albums, GridFixture, DETAIL_HEIGHT,
};

#[gpui::test]
async fn the_close_button_closes_on_the_spring(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    fixture.within(spring_closing_budget("Press the detail's close button"), |fixture| {
        fixture.click_to_first_draw("test-detail-close-album-1");
        assert_eq!(fixture.open_album(), None);
        let frames = fixture.motion_frames(&["album-detail-closing"]);
        let shrinking = frames
            .iter()
            .filter(|frame| frame[0].is_some_and(|panel| panel.size.height < px(DETAIL_HEIGHT)));
        assert!(shrinking.count() > 3, "the detail shrinks on the spring");
        assert_eq!(frames.last(), Some(&vec![None]));
    });
    // The button had the focus, which went back to the card: Space opens it.
    fixture.press_space();
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.finish();
}

#[gpui::test]
async fn a_screen_reader_skips_a_closing_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    assert!(!fixture.screen_reader_skips("test-detail-close"));
    fixture.allow_motion();
    fixture.click_to_first_draw("album-card-album-1-");
    assert!(fixture.screen_reader_skips("test-detail-close"));
    fixture.finish();
}

/// A press on the close button of a detail that closes while another opens
/// reaches nothing, so the other stays open.
#[gpui::test]
async fn a_closing_detail_takes_no_press(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(9)).await;
    // Both rows and either detail are in view.
    fixture.resize_height(1000.);
    fixture.click("album-card-album-4-");
    fixture.allow_motion();
    fixture.click_to_first_draw("album-card-album-1-");
    fixture.within(press_budget("Press a closing detail's button"), |fixture| {
        fixture.click_to_first_draw("test-detail-close-album-4");
    });
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.finish();
}

/// Focus that reaches a closing detail goes back to the album's card, also as
/// the detail comes to rest.
#[gpui::test]
async fn focus_leaves_a_detail_that_comes_to_rest(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    fixture.click_to_first_draw("album-card-album-1-");
    // The next draw is the one at rest.
    fixture.pass_the_springs();
    // Back from the first card, to the last control: the closing detail's.
    fixture.focus_previous();
    assert_eq!(fixture.bounds("album-detail-closing"), None);
    fixture.press_space();
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.finish();
}

#[gpui::test]
async fn closing_with_reduced_motion_gives_the_focus_back_to_the_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.within(press_budget("Press the detail's close button"), |fixture| {
        fixture.click("test-detail-close-album-1");
    });
    assert_eq!(fixture.bounds("album-detail-closing"), None);
    fixture.press_space();
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.finish();
}
