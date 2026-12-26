//! The side pane opens and closes beside the grid at each scroll place, with an album's
//! detail open and without. On every frame the scroll stays inside the content, each card
//! goes in a straight line from its place to its new one as far as the pane has come, each
//! card paints, and the heading's left edge stands where the cards' does. With no detail open,
//! each card also paints its album's picture as large as the card's size leaves it. The pane's
//! closing brings each card back.

use bae_gpui_test_support::shares;
use std::cmp::Ordering;

use bae_gpui_bae_kit::{motion_frame_checks, BridgeAlbumGridFrame, BridgeSpring};
use bae_gpui_components::SIDE_PANE_WIDTH;
use gpui::{px, TestAppContext};

use super::{assert_came_back, bounds, first_column, main_window, still_main_window, toggle};
use crate::{
    grid_fixture::{spring_closing_budget, spring_opening_budget, Albums, GridFixture},
    grid_motion_frame::{
        covers_keep_their_size_and_picture, holds, in_both_windows, views, FAR, WIDE,
    },
};

/// A scroll to the middle of the list's rows.
const MIDDLE: f32 = 900.;

#[derive(Clone, Copy)]
enum Place {
    Top,
    Middle,
    End,
}

/// The album whose detail is open while the pane toggles.
#[derive(Clone, Copy)]
enum Opened {
    None,
    /// The first card of the first row in view.
    First,
    /// The last card of the last row in view.
    Last,
}

/// The left edge of the heading's name.
fn heading_left(fixture: &mut GridFixture) -> f64 {
    f64::from(f32::from(bounds(fixture, "library-view-title").left()))
}

/// The rows of `frame` whose cards are wholly in view, from the top.
fn whole_rows(fixture: &GridFixture, frame: &BridgeAlbumGridFrame) -> Vec<Vec<&'static str>> {
    let mut rows = fixture.rows_of(frame);
    rows.retain(|row| {
        row.iter().all(|&name| {
            let card = frame.view.items[name].rect;
            card.top >= 0. && card.top + card.height <= frame.view.view_height
        })
    });
    rows
}

async fn run(size: (f32, f32), place: Place, open: Opened) {
    let mut fixture = still_main_window(Albums::covered(40), size).await;
    if matches!(open, Opened::None) {
        // The cards have one size beside the open pane and another without it.
        for opening in [true, false] {
            toggle(&mut fixture, opening);
            fixture.settle();
            fixture.decode_covers();
        }
    }
    fixture.allow_motion();
    match place {
        Place::Top => {}
        Place::Middle => fixture.scroll(MIDDLE),
        Place::End => fixture.scroll(FAR),
    }
    let card = match open {
        Opened::None => None,
        Opened::First => Some(fixture.rows()[0][0]),
        Opened::Last => fixture.rows().last().and_then(|row| row.last()).copied(),
    };
    if let Some(card) = card {
        fixture.click_to_first_draw(card);
        fixture.motion();
    }
    let start = fixture.shown();
    for opening in [true, false] {
        let before = fixture.shown();
        // How far the heading's name stands right of the first column's cards at rest.
        let offset = heading_left(&mut fixture) - first_column(&before);
        toggle(&mut fixture, opening);
        let (drawn, headings): (Vec<_>, Vec<_>) = fixture
            .each_motion_frame(|fixture| {
                ((fixture.shown(), fixture.pictures()), heading_left(fixture))
            })
            .into_iter()
            .unzip();
        let (frames, pictures): (Vec<_>, Vec<_>) = drawn.into_iter().unzip();
        let after = frames.last().expect("the spring has frames");
        let shares = shares(BridgeSpring::Pane, frames.len());
        holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
        holds(motion_frame_checks::items_follow_path(
            &views(&frames),
            &before.view,
            &after.view,
            &shares,
        ));
        // A card whose place at rest is out of the view paints nothing there.
        let mut rest = after.clone();
        rest.view.items.retain(|_, card| after.view.shows_middle(card.rect));
        holds(motion_frame_checks::items_paint(&views(&frames), &rest.view));
        if matches!(open, Opened::None) {
            for (frame, pictures) in frames.iter().zip(&pictures) {
                holds(covers_keep_their_size_and_picture(frame, pictures));
            }
        }
        // The pane takes columns from the grid and gives them back, and an album from the
        // top of the view stays in the first row.
        if let (Place::Middle, Opened::None) = (place, open) {
            let (was, now) = (whole_rows(&fixture, &before), whole_rows(&fixture, after));
            let columns = now[0].len().cmp(&was[0].len());
            let due = if opening { Ordering::Less } else { Ordering::Greater };
            assert_eq!(columns, due, "{was:?} then {now:?}");
            let top = &was[..if opening { 2 } else { 1 }];
            assert!(
                top.iter().flatten().any(|album| now[0].contains(album)),
                "{was:?} then {now:?}"
            );
        }
        // The first column's left edge goes from its place to its new one as the pane does.
        let (from, to) = (first_column(&before), first_column(after));
        for (frame, (left, share)) in headings.into_iter().zip(&shares).enumerate() {
            let due = from + (to - from) * share + offset;
            assert!(
                (left - due).abs() <= 1.5,
                "frame {frame}: the heading stands at {left}, not {due}"
            );
        }
    }
    assert_came_back(&start, &fixture.shown());
    fixture.finish();
}

mod the_side_pane_opens_and_closes {
    use super::*;

    in_both_windows! {
        at_the_top: run(Place::Top, Opened::None);
        in_the_middle: run(Place::Middle, Opened::None);
        at_the_end: run(Place::End, Opened::None);
        in_the_middle_with_a_detail_open: run(Place::Middle, Opened::First);
        at_the_end_with_the_last_album_open: run(Place::End, Opened::Last);
    }
}

/// Cards built after the detail cross its row as the pane closes, under its panel, which
/// each frame's record checks.
#[gpui::test]
async fn cards_built_after_the_detail(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.scroll(MIDDLE);
    let card = fixture.rows()[0][0];
    fixture.click_to_first_draw(card);
    fixture.motion();
    toggle(&mut fixture, true);
    fixture.motion();
    // The scroll away drops the detail and the cards around it, and the scroll back builds
    // them again, the cards below the detail after it.
    let offset = fixture.shown().view.offset as f32;
    fixture.scroll(-offset);
    fixture.scroll(offset);
    toggle(&mut fixture, false);
    let crossed = fixture.motion().iter().any(|frame| {
        frame.detail.is_some_and(|detail| {
            frame.view.items.values().any(|card| {
                card.rect.top < detail.top + detail.height
                    && card.rect.top + card.rect.height > detail.top
            })
        })
    });
    assert!(crossed, "no card crosses under the panel");
    fixture.finish();
}

/// A scroll far from where the cards of a toggle stood asks for the rows near the view, not
/// for every row between.
#[gpui::test]
async fn a_far_scroll_during_the_motion_asks_for_rows_near_the_view(_cx: &mut TestAppContext) {
    let mut fixture = still_main_window(Albums::flat(400), WIDE).await;
    fixture.allow_motion();
    toggle(&mut fixture, true);
    fixture.frame();
    let before = fixture.line.calls().len();
    fixture.scroll_before_answers(FAR);
    fixture.frame();
    fixture.assert_asked_for_at_most(before, 100);
    fixture.finish();
}

/// The pane takes the right of the window, where the row's last card is.
#[gpui::test]
async fn a_card_the_pane_has_yet_to_cover_takes_a_click(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    let card = *fixture.rows()[0].last().expect("the first row has a card");
    toggle(&mut fixture, true);
    assert!(bounds(&mut fixture, card).center().x > px(WIDE.0) - SIDE_PANE_WIDTH);
    fixture.within(spring_opening_budget("Press a card the pane has yet to cover"), |fixture| {
        fixture.click_to_first_draw(card);
        fixture.motion();
    });
    assert!(fixture.bounds(GridFixture::detail_of(card)).is_some());
    fixture.finish();
}

/// The card's final place is under the pane as the pane starts to close.
#[gpui::test]
async fn a_press_on_the_closing_pane_opens_no_card(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    let card = *fixture.rows()[0].last().expect("the first row has a card");
    let place = bounds(&mut fixture, card).center();
    assert!(place.x > px(WIDE.0) - SIDE_PANE_WIDTH);
    toggle(&mut fixture, true);
    fixture.motion();
    fixture.within(spring_closing_budget("Press the closing pane"), |fixture| {
        toggle(fixture, false);
        fixture.click_at_to_first_draw(place);
        fixture.motion();
    });
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}
