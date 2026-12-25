use gpui::{px, size, Pixels, TestAppContext};

use crate::grid_fixture::{opening_budget, press_budget, scroll_budget, Albums, GridFixture};

const FIRST: &str = "artist-group-pinned-artist-1";
const SECOND: &str = "artist-group-pinned-artist-2";
const NEXT_HEADING: &str = "artist-group-heading-artist-2";

#[gpui::test]
async fn stays_and_is_pushed(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    fixture.within(scroll_budget(), |fixture| fixture.scroll(700.));
    assert_eq!(fixture.bounds(FIRST).expect("the strip stays").origin.y, Pixels::ZERO);
    let next = fixture.bounds(NEXT_HEADING).expect("the next heading is in view");
    fixture.within(scroll_budget(), |fixture| fixture.scroll(f32::from(next.origin.y) - 10.));
    let pushed = fixture.bounds(FIRST).expect("the strip shows while it is pushed");
    let next = fixture.bounds(NEXT_HEADING).expect("the next heading is in view");
    assert!(pushed.origin.y < Pixels::ZERO);
    assert_eq!(pushed.bottom(), next.origin.y);
    fixture.within(scroll_budget(), |fixture| fixture.scroll(20.));
    assert!(fixture.bounds(FIRST).is_none());
    assert_eq!(fixture.bounds(SECOND).expect("the next strip pins").origin.y, Pixels::ZERO);
    fixture.finish();
}

/// The strip stays where it is, over the cards, as an album's detail opens
/// under it.
#[gpui::test]
async fn stays_through_a_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    fixture.within(scroll_budget(), |fixture| fixture.scroll(210.));
    // The detail takes the third row out of view, so the list reads a shorter
    // window.
    let press = opening_budget("Press a card").allow_draws(
        6,
        "a press's four draws, core's place of the open album's card and the list's rows at the \
         window the detail leaves in view",
    );
    fixture.allow_motion();
    let strip = fixture.bounds(FIRST).expect("the strip stays");
    assert_eq!(strip.origin.y, Pixels::ZERO);
    fixture.within(press, |fixture| fixture.click_to_first_draw("album-card-album-4-artist-1"));
    let strips = fixture.each_motion_frame(|fixture| {
        fixture.assert_no_card_over_strip(FIRST);
        fixture.bounds(FIRST)
    });
    assert!(strips.iter().all(|at| *at == Some(strip)), "the strip moves: {strips:?}");
    assert!(fixture.bounds("album-detail").is_some());
    fixture.finish();
}

/// An open album's detail scrolled to the top covers the strip, which takes no
/// press under it.
#[gpui::test]
async fn an_open_detail_covers_the_strip(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    fixture.click("album-card-album-1-artist-1");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top));
    let detail = fixture.bounds("album-detail").expect("the detail is on top");
    assert_eq!(detail.origin.y, Pixels::ZERO);
    fixture.within(press_budget("Press the covered strip"), |fixture| fixture.click(FIRST));
    assert!(fixture.read(|cx| fixture.ui.read(cx).library_pages().is_empty()));
    fixture.finish();
}

#[gpui::test]
async fn strip_keeps_to_the_grids_column(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[30, 30])).await;
    fixture.window.resize(size(px(1600.), px(600.)));
    fixture.group_by_artist(true);
    fixture.within(scroll_budget(), |fixture| fixture.scroll(100.));
    let pinned = fixture.bounds(FIRST).expect("the strip stays");
    assert_eq!((pinned.origin.x, pinned.size.width), (px(180.), px(1240.)));
    fixture.finish();
}
