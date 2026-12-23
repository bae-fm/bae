//! The heading over the grid moves with a change of the grid's that moves the
//! scroll into the heading's collapse, in the Mac tests' two window sizes.

use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{spring_closing_budget, Albums, GridFixture},
    grid_motion_frame::in_both_windows,
};

/// How far the heading has collapsed, of its whole collapse.
fn collapse(fixture: &GridFixture) -> f32 {
    let mut heading = HeaderCollapse::default();
    heading.update(fixture.offset());
    heading.progress()
}

/// Close a detail scrolled past the heading's collapse, over six albums: two
/// rows of cards, which fill less than the window. The grid comes back to its
/// top, and the heading opens in the same frames as the cards.
async fn closes_on_a_short_list(size: (f32, f32)) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.resize(size.0, size.1);
    // The detail is high enough for the grid to scroll, and low enough for the
    // second row to stay in view.
    fixture.list_tracks(14);
    fixture.allow_motion();
    let rows = fixture.shown().rows();
    let (opened, below) = (rows[0][0], rows[1][0]);
    fixture.click_to_first_draw(opened);
    fixture.motion();
    fixture.scroll(120.);
    assert_eq!(collapse(&fixture), 1.);

    let start = fixture.top_of(below);
    fixture.within(spring_closing_budget("Close a scrolled detail by its card"), |fixture| {
        fixture.click_to_first_draw(opened);
        let frames =
            fixture.each_motion_frame(|fixture| (collapse(fixture), fixture.top_of(below)));
        let (collapsed, end) = *frames.last().expect("the spring has frames");
        assert_eq!(collapsed, 0., "the grid ends at its top, with the heading open");
        let mut on_the_way = 0;
        for (collapsed, top) in &frames {
            let opening = 1. - collapsed;
            let moved = (*top - start) / (end - start);
            assert!((opening - moved).abs() <= 0.04, "the heading {opening}, the card {moved}");
            on_the_way += usize::from(opening > 0.02 && opening < 0.98);
        }
        assert!(on_the_way > 1, "the heading shows on its way on {on_the_way} frames");
    });
    let rest = (fixture.offsets_reported(), fixture.top_of(below));
    fixture.frame();
    assert_eq!((fixture.offsets_reported(), fixture.top_of(below)), rest);
    fixture.finish();
}

in_both_windows! {
    closing_on_a_short_list_opens_the_heading_with_the_cards: closes_on_a_short_list();
}
