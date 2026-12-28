//! A detail opens, switches and closes on the spring at each scroll place of
//! the list, for an album of the last row in view and one of the first, in the
//! Mac tests' two window sizes.

use bae_gpui_bae_kit::{frame_checks, motion_frame_checks, BridgeSpring};
use bae_gpui_test_support::shares;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{spring_closing_budget, spring_opening_budget, Albums, GridFixture},
    grid_motion_frame::{detail_in_view, holds, in_both_windows, views, FAR},
    test_detail::DETAIL_HEIGHT,
};

#[derive(Clone, Copy)]
enum Place {
    Top,
    Middle,
    End,
    /// Thirteen points short of the end, where a detail that opens in the last
    /// row moves the scroll offset by less than a row's gap.
    ShortOfEnd,
}

#[derive(Clone, Copy)]
enum Row {
    First,
    Last,
}

in_both_windows! {
    from_the_top_of_the_list_in_the_last_row: opens_switches_and_closes(Place::Top, Row::Last);
    from_the_top_of_the_list_in_the_first_row: opens_switches_and_closes(Place::Top, Row::First);
    from_the_middle_in_the_last_row: opens_switches_and_closes(Place::Middle, Row::Last);
    from_the_middle_in_the_first_row: opens_switches_and_closes(Place::Middle, Row::First);
    from_the_end_in_the_last_row: opens_switches_and_closes(Place::End, Row::Last);
    from_the_end_in_the_first_row: opens_switches_and_closes(Place::End, Row::First);
    thirteen_points_short_of_the_end_in_the_last_row: opens_switches_and_closes(
        Place::ShortOfEnd,
        Row::Last
    );
    cards_coming_into_view_move_from_the_old_rows: arrivals_move_up();
}

/// The grid of 40 albums in a window of `size`, with its motions running.
async fn scrolled_to(size: (f32, f32), place: Place) -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.resize(size.0, size.1);
    match place {
        Place::Top => {}
        Place::Middle => fixture.scroll_to_the_middle(),
        Place::End => fixture.scroll(FAR),
        Place::ShortOfEnd => {
            fixture.scroll(FAR);
            fixture.scroll(-13.);
        }
    }
    fixture.allow_motion();
    fixture
}

/// Open the detail of the first card of the row, open the card beside it in its
/// place, and close that one.
async fn opens_switches_and_closes(size: (f32, f32), place: Place, row: Row) {
    let mut fixture = scrolled_to(size, place).await;
    // A row with a card beside the opened one: the last row of the list can
    // have one card.
    let rows: Vec<_> = fixture.rows().into_iter().filter(|row| row.len() >= 2).collect();
    let cards = match row {
        Row::First => rows.first(),
        Row::Last => rows.last(),
    };
    let cards = cards.expect("a row of the view has two cards");
    let (opened, beside) = (cards[0], cards[1]);

    let before = fixture.shown();
    fixture.within(spring_opening_budget("Open a detail on the spring"), |fixture| {
        fixture.click_to_first_draw(opened);
        let frames = fixture.motion();
        let after = frames.last().expect("the spring has frames");
        holds(frame_checks::cards_in_own_rows(&frames));
        holds(motion_frame_checks::held_item_stays(
            &views(&frames),
            opened,
            &before.view,
            &after.view,
        ));
        let shares = shares(BridgeSpring::Rows, frames.len());
        holds(motion_frame_checks::items_follow_path(
            &views(&frames),
            &before.view,
            &after.view,
            &shares,
        ));
        holds(frame_checks::rows_follow_detail(&frames));
        // In the last row of the view the detail opens below the view, and the
        // grid draws none of it.
        if detail_in_view(after) {
            holds(frame_checks::detail_grows(&frames, f64::from(DETAIL_HEIGHT), &shares));
        }
    });

    let before = fixture.shown();
    fixture.within(spring_opening_budget("Press the card beside the open one"), |fixture| {
        fixture.click_to_first_draw(beside);
        let frames = fixture.motion();
        holds(frame_checks::cards_in_own_rows(&frames));
        if detail_in_view(&before) {
            let after = frames.last().expect("the spring has frames");
            holds(frame_checks::detail_stays(&frames, &before, after));
        }
    });

    let before = fixture.shown();
    fixture.within(spring_closing_budget("Close a detail on the spring"), |fixture| {
        fixture.click_to_first_draw(beside);
        let frames = fixture.motion();
        let after = frames.last().expect("the spring has frames");
        assert!(after.detail.is_none() && after.closing.is_none());
        holds(frame_checks::cards_in_own_rows(&frames));
        holds(motion_frame_checks::held_item_stays(
            &views(&frames),
            beside,
            &before.view,
            &after.view,
        ));
        holds(frame_checks::rows_follow_detail(&frames));
        // In the last row at the end of the list the detail stands below the
        // view, and closes unseen.
        if detail_in_view(&before) {
            let shares = shares(BridgeSpring::Rows, frames.len());
            holds(frame_checks::detail_shrinks(&frames, f64::from(DETAIL_HEIGHT), &shares));
        }
    });
    fixture.finish();
}

/// Close a detail at the top of the list: the cards that come into view move up
/// from where the old rows put them.
async fn arrivals_move_up(size: (f32, f32)) {
    let mut fixture = scrolled_to(size, Place::Top).await;
    let opened = fixture.rows()[0][0];
    fixture.click_to_first_draw(opened);
    fixture.motion();
    let before = fixture.shown();
    fixture.within(spring_closing_budget("Close a detail by its card"), |fixture| {
        fixture.click_to_first_draw(opened);
        let frames = fixture.motion();
        let after = frames.last().expect("the spring has frames");
        let shares = shares(BridgeSpring::Rows, frames.len());
        holds(frame_checks::arrivals_move_up(&frames, &before, after, &shares));
    });
    assert!(fixture.bounds("test-detail-album-1").is_none());
    fixture.finish();
}
