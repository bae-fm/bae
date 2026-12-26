//! The heading over the grid moves with a change of the grid's that moves the
//! scroll into the heading's collapse, in the Mac tests' two window sizes.

use bae_gpui_bae_kit::motion_frame_checks;
use bae_gpui_work_budgets::spring_closing_budget;
use gpui::{Pixels, TestAppContext};

use crate::{
    grid_app_tests::library_frame_time_tests::{motion, Display, ONE_HUNDRED_TWENTY, SIXTY},
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::{holds, in_both_windows, views},
};

/// Where the name in the drawn heading stands, which a collapsing heading raises.
fn drawn_heading(fixture: &mut GridFixture) -> Pixels {
    fixture.top_of("library-view-title")
}

/// Six albums in two rows of cards, which fill less than a window of `size`, with
/// the first album's detail open and scrolled past the heading's collapse. Also
/// the card that opened it, the first card of the row below, and where the drawn
/// heading stood before the detail opened.
async fn scrolled_open_on_a_short_list(
    size: (f32, f32),
) -> (GridFixture, &'static str, &'static str, Pixels) {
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
    (fixture, opened, below, open)
}

/// Close a detail scrolled past the heading's collapse, over six albums. The
/// grid comes back to its top, and the heading opens in the same frames as the
/// cards.
async fn closes_on_a_short_list(size: (f32, f32)) {
    let (mut fixture, opened, below, open) = scrolled_open_on_a_short_list(size).await;
    assert_eq!(fixture.heading_collapse(), 1.);
    let collapsed = drawn_heading(&mut fixture);
    assert!(collapsed < open, "the drawn heading stays at {collapsed}");

    let before = fixture.shown();
    fixture.within(spring_closing_budget("Close a scrolled detail"), |fixture| {
        fixture.click_to_first_draw(opened);
        let motion = fixture.each_motion_frame(|fixture| {
            (fixture.heading_collapse(), drawn_heading(fixture), fixture.shown())
        });
        let collapsed_at_end = motion.last().map(|(collapse, _, _)| *collapse);
        assert_eq!(collapsed_at_end, Some(0.), "the grid ends at its top, with the heading open");
        // The cards go as far along their way as the heading has opened.
        let opening: Vec<_> =
            motion.iter().map(|(collapse, _, _)| f64::from(1. - collapse)).collect();
        let (headings, frames): (Vec<_>, Vec<_>) =
            motion.into_iter().map(|(_, heading, frame)| (heading, frame)).unzip();
        let after = frames.last().expect("the spring has frames");
        holds(motion_frame_checks::items_follow_path(
            &views(&frames),
            &before.view,
            &after.view,
            &opening,
        ));
        // The drawn heading has come as far along its way as the card below the detail has
        // along its own, as closely as whole pixels tell.
        assert_eq!(headings.last(), Some(&open));
        let (from, to) = (before.view.items[below].rect.top, after.view.items[below].rect.top);
        for (number, (at, frame)) in headings.iter().zip(&frames).enumerate() {
            let heading = f64::from((*at - collapsed) / (open - collapsed));
            let card = (frame.view.items[below].rect.top - from) / (to - from);
            assert!(
                (heading - card).abs() <= 0.04,
                "frame {number}: the heading has come {heading} of its way and the card {card}"
            );
        }
        let on_the_way = headings.iter().filter(|&&at| at > collapsed && at < open).count();
        assert!(on_the_way > 1, "the heading shows on its way on {on_the_way} frames");
    });
    let rest = (fixture.scroll_place(), fixture.top_of(below), drawn_heading(&mut fixture));
    fixture.frame();
    let next = (fixture.scroll_place(), fixture.top_of(below), drawn_heading(&mut fixture));
    assert_eq!(next, rest);
    fixture.finish();
}

/// Each frame of the close's spring draws once, the heading with the cards.
async fn draws_the_heading_and_the_cards_once(size: (f32, f32), display: Display) {
    let (mut fixture, opened, _, _) = scrolled_open_on_a_short_list(size).await;
    fixture.show_at(display.hz);
    // A card that leaves a still pointer draws the hover's end too, so press
    // where the card stays under the pointer on its way down.
    let card = fixture.bounds(opened).expect("the card shows under the heading");
    let press = gpui::point(card.center().x, card.bottom() - gpui::px(20.));
    let interaction = "Close a scrolled detail under the heading";
    motion(&mut fixture, display, display.close, interaction, |fixture| {
        fixture.click_at_to_first_draw(press)
    });
    fixture.finish();
}

in_both_windows! {
    closing_on_a_short_list_opens_the_heading_with_the_cards: closes_on_a_short_list();
    each_frame_of_a_close_draws_the_heading_and_the_cards_once:
        draws_the_heading_and_the_cards_once(SIXTY);
    each_frame_of_a_close_draws_the_heading_and_the_cards_once_at_120_hz:
        draws_the_heading_and_the_cards_once(ONE_HUNDRED_TWENTY);
}
