//! Nothing moves once the person's scroll comes to rest, in the Mac tests' two
//! window sizes.

use std::collections::HashMap;

use bae_gpui_bae_kit::BridgeAlbumGridRect;
use gpui::{px, Pixels, TestAppContext};

use crate::{
    grid_fixture::{scroll_budget, Albums, GridFixture},
    grid_motion_frame::in_both_windows,
};

/// How often the grid has told the heading where to be, where the name in the
/// drawn heading stands, and where each card the window shows stands in the
/// grid's view.
fn places(fixture: &mut GridFixture) -> (usize, Pixels, HashMap<String, BridgeAlbumGridRect>) {
    let cards = fixture.shown().cards.into_iter().map(|(name, card)| (name, card.rect)).collect();
    (fixture.offsets_reported(), fixture.top_of("library-view-title"), cards)
}

/// Scroll `points` down the grid under the library's heading, then show frames:
/// the heading and the cards stay where the scroll left them.
async fn rests_after_a_scroll(size: (f32, f32), points: f32) {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.stand_in_main_window();
    fixture.resize(size.0, size.1);
    fixture.allow_motion();
    let card = "album-card-album-7-";
    let start = places(&mut fixture).2[card].top;
    fixture.within(scroll_budget(), |fixture| {
        fixture.scroll(points);
        assert_eq!(fixture.offset(), px(points), "the heading follows the scroll");
        let rest = places(fixture);
        assert_eq!(rest.2[card].top, start - f64::from(points));
        for (frame, at) in fixture.each_motion_frame(places).into_iter().enumerate() {
            assert_eq!(at, rest, "frame {frame} moves after the scroll rests");
        }
    });
    fixture.finish();
}

in_both_windows! {
    nothing_moves_after_a_scroll_that_rests_half_collapsed: rests_after_a_scroll(30.);
    nothing_moves_after_a_scroll_past_the_collapse: rests_after_a_scroll(300.);
}
