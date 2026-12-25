//! The heading over the grid moves with a change of the grid's that moves the
//! scroll into the heading's collapse, in the Mac tests' two window sizes.

use bae_gpui_bae_kit::frame_checks;
use bae_gpui_services::header_collapse::HeaderCollapse;
use bae_gpui_work_budgets::spring_closing_under_heading_budget;
use gpui::{Pixels, TestAppContext};

use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::{holds, in_both_windows},
};

/// How far the heading has collapsed, of its whole collapse.
fn collapse(fixture: &GridFixture) -> f32 {
    let mut heading = HeaderCollapse::default();
    heading.update(fixture.offset());
    heading.progress()
}

/// Where the name in the drawn heading stands, which a collapsing heading raises.
fn drawn_heading(fixture: &mut GridFixture) -> Pixels {
    fixture.top_of("library-view-title")
}

/// Close a detail scrolled past the heading's collapse, over six albums: two
/// rows of cards, which fill less than the window. The grid comes back to its
/// top, and the heading opens in the same frames as the cards.
async fn closes_on_a_short_list(size: (f32, f32)) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.stand_in_main_window();
    fixture.resize(size.0, size.1);
    // The detail is high enough for the grid to scroll, and low enough for the
    // second row to stay in view.
    fixture.list_tracks(12);
    fixture.allow_motion();
    let rows = fixture.rows();
    let (opened, below) = (rows[0][0], rows[1][0]);
    let open = drawn_heading(&mut fixture);
    fixture.click_to_first_draw(opened);
    fixture.motion();
    fixture.scroll(120.);
    assert_eq!(collapse(&fixture), 1.);
    let collapsed = drawn_heading(&mut fixture);
    assert!(collapsed < open, "the drawn heading stays at {collapsed}");

    let before = fixture.shown();
    fixture.within(spring_closing_under_heading_budget(), |fixture| {
        fixture.click_to_first_draw(opened);
        let motion = fixture.each_motion_frame(|fixture| {
            (collapse(fixture), drawn_heading(fixture), fixture.shown())
        });
        let collapsed_at_end = motion.last().map(|(collapse, _, _)| *collapse);
        assert_eq!(collapsed_at_end, Some(0.), "the grid ends at its top, with the heading open");
        // The cards go as far along their way as the heading has opened.
        let opening: Vec<_> =
            motion.iter().map(|(collapse, _, _)| f64::from(1. - collapse)).collect();
        let (headings, frames): (Vec<_>, Vec<_>) =
            motion.into_iter().map(|(_, heading, frame)| (heading, frame)).unzip();
        let after = frames.last().expect("the spring has frames");
        holds(frame_checks::cards_follow_path(&frames, &before, after, &opening));
        // The drawn heading has come as far along its way as the card below the detail has
        // along its own, as closely as whole pixels tell.
        assert_eq!(headings.last(), Some(&open));
        let (from, to) = (before.cards[below].rect.top, after.cards[below].rect.top);
        for (number, (at, frame)) in headings.iter().zip(&frames).enumerate() {
            let heading = f64::from((*at - collapsed) / (open - collapsed));
            let card = (frame.cards[below].rect.top - from) / (to - from);
            assert!(
                (heading - card).abs() <= 0.04,
                "frame {number}: the heading has come {heading} of its way and the card {card}"
            );
        }
        let on_the_way = headings.iter().filter(|&&at| at > collapsed && at < open).count();
        assert!(on_the_way > 1, "the heading shows on its way on {on_the_way} frames");
    });
    let rest = (fixture.offsets_reported(), fixture.top_of(below), drawn_heading(&mut fixture));
    fixture.frame();
    let next = (fixture.offsets_reported(), fixture.top_of(below), drawn_heading(&mut fixture));
    assert_eq!(next, rest);
    fixture.finish();
}

in_both_windows! {
    closing_on_a_short_list_opens_the_heading_with_the_cards: closes_on_a_short_list();
}
