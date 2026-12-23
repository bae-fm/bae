//! Nothing moves once the person's scroll comes to rest, in the Mac tests' two
//! window sizes.

use gpui::{px, TestAppContext};

use crate::{
    grid_fixture::{scroll_budget, Albums, GridFixture},
    grid_motion_frame::in_both_windows,
};

/// Scroll `points` down the grid, then show frames: the heading and the cards
/// stay where the scroll left them.
async fn rests_after_a_scroll(size: (f32, f32), points: f32) {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.resize(size.0, size.1);
    fixture.allow_motion();
    let card = "album-card-album-11-";
    let start = fixture.top_of(card);
    fixture.within(scroll_budget(), |fixture| {
        fixture.scroll(points);
        assert_eq!(fixture.offset(), px(points), "the heading follows the scroll");
        assert_eq!(fixture.top_of(card), start - px(points));
        let rest = (fixture.offsets_reported(), fixture.top_of(card));
        for _ in fixture.motion_frames(&[]) {}
        assert_eq!((fixture.offsets_reported(), fixture.top_of(card)), rest);
    });
    fixture.finish();
}

in_both_windows! {
    nothing_moves_after_a_scroll_that_rests_half_collapsed: rests_after_a_scroll(30.);
    nothing_moves_after_a_scroll_past_the_collapse: rests_after_a_scroll(300.);
}
