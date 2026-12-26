//! The person clicks one card again and again, as fast as a hand does: each
//! click opens or closes its detail, and the next one lands while the last
//! change is still on its spring. The clicked card stays where it is, no frame
//! draws two cards over each other, and the grid rests where the same clicks
//! leave it when each waits for the last one's spring.

use std::collections::HashMap;

use gpui::TestAppContext;

use crate::{
    grid_fixture::{spring_closing_budget, spring_opening_budget, Albums, GridFixture},
    grid_motion_frame::{holds, in_both_windows, views},
};
use bae_gpui_bae_kit::{frame_checks, motion_frame_checks, BridgeAlbumGridFrame, BridgeFrameItem};
use bae_gpui_work_budgets::WorkBudget;

/// The frames at 60 Hz within which a detail's spring comes to rest.
const SPRING: u32 = 32;

in_both_windows! {
    clicks_as_fast_as_a_hand_with_more_recorded_gaps: rests_as_after_slow_clicks([43, 24]);
    two_quick_clicks_after_the_first: keeps_the_card_through_clicks([6, 6]);
    two_very_quick_clicks_after_the_first: keeps_the_card_through_clicks([2, 2]);
    click_on_the_card_beside_while_the_first_spring_runs: opens_the_card_beside_mid_spring();
}

/// The grid of 40 albums in a window of `size`, with its motions running.
async fn grid(size: (f32, f32)) -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.resize(size.0, size.1);
    fixture.allow_motion();
    fixture
}

/// Each click's press and core's place of its card, and a draw on each frame a
/// spring moves on before the next click takes it over.
fn sequence_budget(gaps: [u32; 2]) -> WorkBudget {
    let moving = gaps.iter().map(|gap| (*gap).min(SPRING)).sum::<u32>() + SPRING;
    WorkBudget::discrete("Click one card three times").allow_draws(
        3 * 6 + moving as usize,
        "each click's press and reads, and a draw on each frame of a spring",
    )
}

/// Click `card`, then once more after each of `gaps` frames, and take each
/// frame until the last click's spring rests.
fn click_again_and_again(
    fixture: &mut GridFixture,
    card: &'static str,
    gaps: [u32; 2],
) -> Vec<BridgeAlbumGridFrame> {
    fixture.click_to_first_draw(card);
    let mut frames = vec![fixture.shown()];
    for gap in gaps {
        for _ in 0..gap {
            fixture.frame();
            frames.push(fixture.shown());
        }
        fixture.click_to_first_draw(card);
        frames.push(fixture.shown());
    }
    holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
    frames.extend(fixture.motion());
    frames
}

/// Three clicks on the first card, `gaps` frames apart, keep it where it is and
/// leave its detail open.
fn click_three_times(fixture: &mut GridFixture, gaps: [u32; 2]) -> &'static str {
    let before = fixture.shown();
    let card = fixture.rows_of(&before)[0][0];
    fixture.within(sequence_budget(gaps), |fixture| {
        let frames = click_again_and_again(fixture, card, gaps);
        holds(frame_checks::cards_in_own_rows(&frames));
        holds(motion_frame_checks::held_item_stays(
            &views(&frames),
            card,
            &before.view,
            &before.view,
        ));
    });
    fixture.assert_shows_open(&[card]);
    card
}

async fn keeps_the_card_through_clicks(size: (f32, f32), gaps: [u32; 2]) {
    let mut fixture = grid(size).await;
    click_three_times(&mut fixture, gaps);
    fixture.finish();
}

/// The cards of `cards` that the frame paints. A card that a spring took out of the view stays
/// in the frame the spring rests on, painting nothing, until the grid draws again.
fn painted(mut cards: HashMap<String, BridgeFrameItem>) -> HashMap<String, BridgeFrameItem> {
    cards.retain(|_, card| card.opacity > 0.);
    cards
}

/// The quick clicks rest at the scroll, the detail and the cards that a close
/// and an open leave, each with the grid at rest.
async fn rests_as_after_slow_clicks(size: (f32, f32), gaps: [u32; 2]) {
    let mut fixture = grid(size).await;
    let card = click_three_times(&mut fixture, gaps);
    let quick = (fixture.offset(), fixture.shown());
    for budget in [
        spring_closing_budget("Close a detail on the spring"),
        spring_opening_budget("Open a detail on the spring"),
    ] {
        fixture.within(budget, |fixture| {
            fixture.click_to_first_draw(card);
            fixture.motion();
        });
    }
    let slow = fixture.shown();
    assert_eq!(fixture.offset(), quick.0);
    assert_eq!(slow.detail, quick.1.detail);
    assert_eq!(painted(slow.view.items), painted(quick.1.view.items));
    fixture.finish();
}

/// A click on the second card while the first card's detail opens: the second
/// card stays where it is, and the detail ends open under it.
async fn opens_the_card_beside_mid_spring(size: (f32, f32)) {
    let mut fixture = grid(size).await;
    let before = fixture.shown();
    let rows = fixture.rows_of(&before);
    let (first, beside) = (rows[0][0], rows[0][1]);
    let budget = spring_opening_budget("Press the card beside one that opens")
        .allow_draws(6 + 1 + 6 + SPRING as usize, "two presses with their reads and one spring");
    fixture.within(budget, |fixture| {
        fixture.click_to_first_draw(first);
        let mut frames = vec![fixture.shown()];
        fixture.frame();
        frames.push(fixture.shown());
        fixture.click_to_first_draw(beside);
        frames.push(fixture.shown());
        holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
        frames.extend(fixture.motion());
        holds(frame_checks::cards_in_own_rows(&frames));
        holds(motion_frame_checks::held_item_stays(
            &views(&frames),
            beside,
            &before.view,
            &before.view,
        ));
    });
    fixture.assert_shows_open(&[beside]);
    fixture.finish();
}
