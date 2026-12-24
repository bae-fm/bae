//! The window resizes across a column count, and the cards move on the spring
//! from where they stand, in the Mac tests' two window sizes.

use bae_gpui_album_grid::spring_config;
use bae_gpui_bae_kit::BridgeAlbumGridSpring;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, SpringState, TestAppContext};

use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::{
        assert_rest_moves_nothing, distance, in_both_windows, GridMotionFrame, FAR, WIDE,
    },
};

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Middle,
    End,
}

/// The work limit of a resize that changes the columns, at 60 Hz.
fn change_budget() -> WorkBudget {
    WorkBudget::discrete("Change the grid's columns on the spring").allow_draws(
        35,
        "the resize, the list's rows at the positions now in view and a draw on each frame of \
         the spring",
    )
}

/// The work limit of a second resize while the cards still move, at 60 Hz.
fn second_change_budget() -> WorkBudget {
    WorkBudget::discrete("Change the grid's columns again").allow_draws(
        53,
        "two resizes, the list's rows at the positions each brings into view and a draw on each \
         frame of the two springs",
    )
}

/// The width that crosses a column count from `size`: the wide window narrows,
/// and the tall one widens.
fn crossing(size: (f32, f32)) -> f32 {
    if size == WIDE {
        size.0 - 300.
    } else {
        size.0 + 300.
    }
}

/// The grid of 40 albums in a window of `size`, with its motions running.
async fn scrolled_to(size: (f32, f32), place: Place) -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.resize(size.0, size.1);
    fixture.scroll(FAR);
    if place == Place::Middle {
        fixture.scroll(-f32::from(fixture.offset()) / 2.);
    }
    fixture.allow_motion();
    fixture
}

/// The share of its way the columns' spring has gone at `frame`, the first
/// frame being 0.
fn progress(frame: usize) -> f32 {
    let start = SpringState { position: 1., velocity: 0. };
    1. - spring_config(BridgeAlbumGridSpring::Grid)
        .step(start, 0., (frame + 1) as f32 / 60.)
        .position
}

/// Each card in view before and after the change stays between its two places
/// on every frame, and while the spring is partway, a card that moves far
/// stands at neither.
fn assert_slides_between(
    frames: &[GridMotionFrame],
    before: &GridMotionFrame,
    after: &GridMotionFrame,
) {
    for (id, start) in &before.cards {
        let Some(end) = after.cards.get(id) else { continue };
        let slack = px(2.) + distance(*start, *end) * 0.02;
        let both = start.union(end).dilate(slack);
        for (index, frame) in frames.iter().enumerate() {
            let card = frame.cards.get(id).unwrap_or_else(|| panic!("frame {index} draws no {id}"));
            assert!(
                both.contains(&card.origin) && both.contains(&card.bottom_right()),
                "frame {index}: {id} at {card:?}, outside {start:?} to {end:?}"
            );
            if distance(*start, *end) > px(20.) && (0.15..=0.85).contains(&progress(index)) {
                assert!(
                    distance(*card, *start) > px(2.) && distance(*card, *end) > px(2.),
                    "frame {index}: {id} stands at {card:?} with the spring partway"
                );
            }
        }
    }
}

async fn slides(size: (f32, f32), place: Place) {
    let mut fixture = scrolled_to(size, place).await;
    let before = fixture.shown();
    let columns = before.rows()[0].len();
    let top = before.top_card();
    fixture.within(change_budget(), |fixture| {
        fixture.resize_to_first_draw(crossing(size));
        fixture.answer_before_any_frame();
        let frames = fixture.motion();
        let after = frames.last().expect("the spring has frames");
        assert_ne!(after.rows()[0].len(), columns);
        assert_slides_between(&frames, &before, after);
        assert_rest_moves_nothing(&frames);
        // The card on top stays where it stands on screen, where the content
        // allows: not at the end of the list.
        if place == Place::Middle {
            let moved = (after.cards[top].top() - before.cards[top].top()).abs();
            assert!(moved <= px(1.), "the card on top moves {moved}");
        }
    });
    fixture.assert_scroll_inside_content();
    fixture.finish();
}

/// A second change comes while the cards slide: they go on from where they
/// stand, at the speed they have, and come to rest in their first columns.
async fn retargets(size: (f32, f32), place: Place) {
    let mut fixture = scrolled_to(size, place).await;
    let columns = fixture.shown().rows()[0].len();
    fixture.within(second_change_budget(), |fixture| {
        fixture.resize_to_first_draw(crossing(size));
        fixture.answer_before_any_frame();
        // Five frames are 83 ms into the slide.
        let slide: Vec<_> = (0..5)
            .map(|_| {
                fixture.frame();
                fixture.shown()
            })
            .collect();
        fixture.resize_to_first_draw(size.0);
        fixture.answer_before_any_frame();
        let turned = fixture.shown();
        let frames = fixture.motion();
        let (earlier, last) = (&slide[3], &slide[4]);
        for (id, now) in &turned.cards {
            let Some(was) = last.cards.get(id) else { continue };
            let moved = distance(*was, *now);
            assert!(moved <= px(1.), "{id} jumps {moved} as the second change comes");
            let carried = earlier.cards.get(id).map_or(px(0.), |card| distance(*card, *was));
            let Some(next) = frames[0].cards.get(id) else { continue };
            let moved = distance(*now, *next);
            assert!(moved <= carried * 3. + px(40.), "{id} moves {moved} after {carried}");
        }
        assert_rest_moves_nothing(&frames);
        assert_eq!(frames.last().expect("the spring has frames").rows()[0].len(), columns);
    });
    fixture.assert_scroll_inside_content();
    fixture.finish();
}

in_both_windows! {
    at_the_middle: slides(Place::Middle);
    at_the_end: slides(Place::End);
    second_change_at_the_middle: retargets(Place::Middle);
    second_change_at_the_end: retargets(Place::End);
}
