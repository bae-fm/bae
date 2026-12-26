//! The side pane stands at the window's trailing side and slides in from that edge. The section
//! beside it takes the rest of the window.

use bae_gpui_bae_kit::{motion_frame_checks, BridgeAlbumGridFrame, BridgeSpring};
use bae_gpui_components::SIDE_PANE_WIDTH;
use bae_gpui_test_support::shares;
use gpui::{px, Bounds, Pixels, TestAppContext};

use super::{assert_came_back, bounds, main_window, still_main_window, toggle};
use crate::{
    grid_fixture::{spring_opening_budget, Albums, GridFixture},
    grid_motion_frame::{detail_in_view, holds, views, WIDE},
};

/// Opens the side pane beside a section that takes the room the pane leaves it.
fn open_beside_a_panel(fixture: &mut GridFixture) {
    fixture.show_parts(|parts| parts.other_section_shown = true);
    toggle(fixture, true);
}

/// Where the pane and the section beside it stand.
fn pane_and_section(fixture: &mut GridFixture) -> (Bounds<Pixels>, Bounds<Pixels>) {
    (bounds(fixture, "side-pane"), bounds(fixture, "other-section"))
}

mod the_pane_is_at_the_left {
    use super::*;

    #[gpui::test]
    async fn open(_cx: &mut TestAppContext) {
        let mut fixture = still_main_window(Albums::flat(40), WIDE).await;
        fixture.read_in("he");
        open_beside_a_panel(&mut fixture);
        fixture.settle();
        let (pane, section) = pane_and_section(&mut fixture);
        assert_eq!((pane.left(), pane.size.width), (px(0.), SIDE_PANE_WIDTH));
        assert_eq!((section.left(), section.right()), (pane.right(), px(WIDE.0)));
        fixture.finish();
    }

    #[gpui::test]
    async fn closed(_cx: &mut TestAppContext) {
        let mut fixture = still_main_window(Albums::flat(40), WIDE).await;
        fixture.read_in("he");
        fixture.show_parts(|parts| parts.other_section_shown = true);
        fixture.settle();
        assert_no_pane(&mut fixture);
        toggle(&mut fixture, true);
        fixture.settle();
        toggle(&mut fixture, false);
        fixture.settle();
        assert_no_pane(&mut fixture);
        fixture.finish();
    }

    #[gpui::test]
    async fn at_the_right_in_english(_cx: &mut TestAppContext) {
        let mut fixture = still_main_window(Albums::flat(40), WIDE).await;
        open_beside_a_panel(&mut fixture);
        fixture.settle();
        let (pane, section) = pane_and_section(&mut fixture);
        assert_eq!((pane.right(), pane.size.width), (px(WIDE.0), SIDE_PANE_WIDTH));
        assert_eq!((section.left(), section.right()), (px(0.), pane.left()));
        fixture.finish();
    }
}

/// The window draws no pane, and the section beside it takes the whole window.
#[track_caller]
fn assert_no_pane(fixture: &mut GridFixture) {
    assert!(fixture.bounds("side-pane").is_none(), "the window draws the closed pane");
    let section = bounds(fixture, "other-section");
    assert_eq!((section.left(), section.right()), (px(0.), px(WIDE.0)));
}

mod import_keeps_the_right_edge_while_the_pane_slides {
    use super::*;

    #[gpui::test]
    async fn with_another_section(_cx: &mut TestAppContext) {
        let mut fixture = main_window(WIDE, 60).await;
        fixture.read_in("he");
        fixture.show_parts(|parts| parts.other_section_shown = true);
        fixture.each_motion_frame(|_| {});
        for opening in [true, false] {
            toggle(&mut fixture, opening);
            let lefts = fixture.each_motion_frame(|fixture| {
                let section = bounds(fixture, "other-section");
                assert_eq!(section.right(), px(WIDE.0));
                // A pane that has closed has left the window.
                let pane_right = match fixture.bounds("side-pane") {
                    Some(pane) => pane.right(),
                    None => px(0.),
                };
                assert_eq!(section.left(), pane_right);
                section.left()
            });
            let partway = lefts.iter().any(|left| *left > px(0.) && *left < SIDE_PANE_WIDTH);
            assert!(partway, "no frame shows the pane partway: {lefts:?}");
        }
        fixture.finish();
    }

    #[gpui::test]
    async fn with_the_library(_cx: &mut TestAppContext) {
        let mut fixture = main_window(WIDE, 60).await;
        fixture.read_in("he");
        open_beside_a_panel(&mut fixture);
        // The first frames show the pane's surface alone, then its content.
        for _ in 0..3 {
            fixture.frame();
        }
        let (pane, section) = pane_and_section(&mut fixture);
        assert!(pane.left() < px(0.) && pane.right() > px(0.), "{pane:?}");
        assert_eq!((section.left(), section.right()), (pane.right(), px(WIDE.0)));
        fixture.finish();
    }
}

/// The first card is at the right of its row. The pane takes the left of the window and gives
/// it back without a card jumping, and the heading's right edge stays with the first column.
#[gpui::test]
async fn the_heading_stays_in_line_with_the_first_column(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    let first = fixture.rows()[0][0];
    fixture.read_in("he");
    assert_eq!(fixture.rows()[0].last(), Some(&first));
    for opening in [true, false] {
        let before: Vec<_> = fixture
            .rows()
            .concat()
            .into_iter()
            .map(|card| (card, bounds(&mut fixture, card)))
            .collect();
        let offset = bounds(&mut fixture, "library-view-title").right()
            - bounds(&mut fixture, first).right();
        toggle(&mut fixture, opening);
        for (card, stood) in before {
            assert_eq!(bounds(&mut fixture, card), stood, "{card} moved at the first draw");
        }
        fixture.each_motion_frame(|fixture| {
            let now =
                bounds(fixture, "library-view-title").right() - bounds(fixture, first).right();
            assert!((now - offset).abs() <= px(1.5), "the heading is {now} from the first column");
        });
    }
    fixture.finish();
}

/// What the window shows, with each card's place counted from the window's left edge. The grid's
/// view begins where the pane ends, so places counted from the view would hide a jump of the whole
/// grid.
fn in_window(fixture: &mut GridFixture) -> BridgeAlbumGridFrame {
    let left = f64::from(f32::from(bounds(fixture, "grid-view").left()));
    let mut frame = fixture.shown();
    for card in frame.view.items.values_mut() {
        card.rect.left += left;
    }
    frame
}

/// Scrolls the grid to its middle, with the first album of the top row open when `detail_open`,
/// and opens and closes the pane. On each frame of both, each card has gone as far along its
/// straight path as the pane has along its own, and the close brings each card back. Each frame's
/// record also checks that no card paints over an open detail.
async fn cards_follow_the_pane_in_the_middle(detail_open: bool) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.read_in("he");
    fixture.scroll_to_the_middle();
    if detail_open {
        // The columns run from the right, so a row's first album is its last card from the left.
        let first = *fixture.rows()[0].last().expect("a row has cards");
        fixture.click_to_first_draw(first);
        fixture.motion();
    }
    let start = in_window(&mut fixture);
    for opening in [true, false] {
        let before = in_window(&mut fixture);
        toggle(&mut fixture, opening);
        let frames = fixture.each_motion_frame(in_window);
        let after = frames.last().expect("the spring has frames");
        let shares = shares(BridgeSpring::Pane, frames.len());
        holds(motion_frame_checks::items_follow_path(
            &views(&frames),
            &before.view,
            &after.view,
            &shares,
        ));
        if detail_open {
            assert!(frames.iter().all(detail_in_view), "a frame shows no detail");
        }
    }
    assert_came_back(&start, &in_window(&mut fixture));
    fixture.finish();
}

#[gpui::test]
async fn no_card_jumps_as_the_pane_opens(_cx: &mut TestAppContext) {
    cards_follow_the_pane_in_the_middle(false).await;
}

#[gpui::test]
async fn no_card_jumps_with_a_detail_open(_cx: &mut TestAppContext) {
    cards_follow_the_pane_in_the_middle(true).await;
}

#[gpui::test]
async fn a_card_the_pane_has_yet_to_cover_takes_a_click_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.read_in("he");
    let card = fixture.rows()[0][0];
    toggle(&mut fixture, true);
    assert!(bounds(&mut fixture, card).center().x < SIDE_PANE_WIDTH);
    fixture.within(spring_opening_budget("Press a card the pane has yet to cover"), |fixture| {
        fixture.click_to_first_draw(card);
        fixture.motion();
    });
    assert!(fixture.bounds(GridFixture::detail_of(card)).is_some());
    fixture.finish();
}
