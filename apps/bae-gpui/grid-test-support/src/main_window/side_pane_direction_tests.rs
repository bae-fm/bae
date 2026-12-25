//! The side pane stands at the window's trailing side and slides in from that edge. The section
//! beside it takes the rest of the window.

use bae_gpui_components::SIDE_PANE_WIDTH;
use gpui::{px, Bounds, Pixels, TestAppContext};

use super::{bounds, main_window, still_main_window, toggle};
use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::WIDE,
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

#[gpui::test]
async fn the_side_pane_opens_at_the_right_in_english(_cx: &mut TestAppContext) {
    let mut fixture = still_main_window(Albums::flat(40), WIDE).await;
    open_beside_a_panel(&mut fixture);
    fixture.settle();
    let (pane, section) = pane_and_section(&mut fixture);
    assert_eq!((pane.right(), pane.size.width), (px(WIDE.0), SIDE_PANE_WIDTH));
    assert_eq!((section.left(), section.right()), (px(0.), pane.left()));
    fixture.finish();
}

#[gpui::test]
async fn the_side_pane_opens_at_the_left_in_hebrew(_cx: &mut TestAppContext) {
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
async fn the_side_pane_slides_in_from_the_left_in_hebrew(_cx: &mut TestAppContext) {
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

/// The first card is at the right of its row. The pane takes the left of the window and gives
/// it back without a card jumping, and the heading's right edge stays with the first column.
#[gpui::test]
async fn no_card_jumps_as_the_pane_turns_in_hebrew(_cx: &mut TestAppContext) {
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

#[gpui::test]
async fn a_card_the_pane_has_yet_to_cover_takes_a_click_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.read_in("he");
    let card = fixture.rows()[0][0];
    toggle(&mut fixture, true);
    assert!(bounds(&mut fixture, card).center().x < SIDE_PANE_WIDTH);
    fixture.click_to_first_draw(card);
    assert!(fixture.open_album().is_some());
    fixture.finish();
}
