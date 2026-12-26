//! The window resizes across a column count, and the cards move on the spring
//! from where they stand, in the Mac tests' two window sizes.

use bae_gpui_bae_kit::{motion_frame_checks, BridgeSpring};
use bae_gpui_test_support::shares;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::{holds, in_both_windows, views, FAR, WIDE},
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
    match place {
        Place::Middle => fixture.scroll_to_the_middle(),
        Place::End => fixture.scroll(FAR),
    }
    fixture.allow_motion();
    fixture
}

async fn slides(size: (f32, f32), place: Place) {
    let mut fixture = scrolled_to(size, place).await;
    let before = fixture.shown();
    let columns = fixture.rows_of(&before)[0].len();
    let top = fixture.top_card(&before);
    fixture.within(change_budget(), |fixture| {
        fixture.resize_to_first_draw(crossing(size));
        fixture.answer_before_any_frame();
        let frames = fixture.motion();
        let after = frames.last().expect("the spring has frames");
        assert_ne!(fixture.rows_of(after)[0].len(), columns);
        let shares = shares(BridgeSpring::Rows, frames.len());
        holds(motion_frame_checks::items_follow_path(
            &views(&frames),
            &before.view,
            &after.view,
            &shares,
        ));
        holds(motion_frame_checks::rest_moves_nothing(&views(&frames)));
        // The card on top stays where it stands on screen, where the content
        // allows: not at the end of the list.
        if place == Place::Middle {
            let moved = (after.view.items[top].rect.top - before.view.items[top].rect.top).abs();
            assert!(moved <= 1., "the card on top moves {moved}");
        }
    });
    fixture.finish();
}

/// A second change comes while the cards slide: they go on from where they
/// stand, at the speed they have, and come to rest in their first columns.
async fn retargets(size: (f32, f32), place: Place) {
    let mut fixture = scrolled_to(size, place).await;
    let columns = fixture.rows()[0].len();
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
        for (id, now) in &turned.view.items {
            let Some(was) = last.view.items.get(id) else { continue };
            let moved = was.rect.distance(now.rect);
            assert!(moved <= 1., "{id} jumps {moved} as the second change comes");
            let carried =
                earlier.view.items.get(id).map_or(0., |card| card.rect.distance(was.rect));
            let Some(next) = frames[0].view.items.get(id) else { continue };
            let moved = now.rect.distance(next.rect);
            assert!(moved <= carried * 3. + 40., "{id} moves {moved} after {carried}");
        }
        holds(motion_frame_checks::rest_moves_nothing(&views(&frames)));
        let last = frames.last().expect("the spring has frames");
        assert_eq!(fixture.rows_of(last)[0].len(), columns);
    });
    fixture.finish();
}

in_both_windows! {
    at_the_middle: slides(Place::Middle);
    at_the_end: slides(Place::End);
    second_change_at_the_middle: retargets(Place::Middle);
    second_change_at_the_end: retargets(Place::End);
}
