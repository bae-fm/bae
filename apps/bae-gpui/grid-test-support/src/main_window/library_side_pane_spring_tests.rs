//! The side pane's opening and closing on one clock with the grid's cards.

use bae_gpui_bae_kit::{motion_frame_checks, BridgeAlbumGridFrame, BridgeSpring};
use bae_gpui_test_support::shares;
use gpui::{px, TestAppContext};

use super::{bounds, first_column, main_window, toggle};
use crate::{
    grid_app_tests::library_frame_time_tests::{
        assert_on_a_spring, motion, Display, ONE_HUNDRED_TWENTY, SIXTY,
    },
    grid_motion_frame::{holds, in_both_windows, views, WIDE},
};

/// The pane and the cards begin their springs together: on each frame a card has gone as far
/// along its way as the pane has along its own. The pane shows its surface in the first
/// frame and its content after it.
#[gpui::test]
async fn one_begin_time(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    let open = fixture.rows()[1][0];
    fixture.click_to_first_draw(open);
    fixture.motion();
    let before = fixture.shown();
    toggle(&mut fixture, true);
    stand_still(&before, &fixture.shown(), "the first draw");
    assert!(fixture.bounds("side-pane").is_none(), "the first frame builds no content");
    let frames = fixture.motion();
    let after = frames.last().unwrap();
    let pane = bounds(&mut fixture, "side-pane");
    assert_eq!(pane.size.width, px(420.));
    assert_eq!(pane.right(), px(WIDE.0));
    let shares = shares(BridgeSpring::Pane, frames.len());
    holds(motion_frame_checks::items_follow_path(
        &views(&frames),
        &before.view,
        &after.view,
        &shares,
    ));
    // The pane's own places on the same frames.
    toggle(&mut fixture, false);
    for share in &shares[..8] {
        fixture.frame();
        let left = bounds(&mut fixture, "side-pane").left();
        let due = WIDE.0 - 420. * (1. - *share as f32);
        assert!((left - px(due)).abs() <= px(1.), "the pane stands at {left}, not {due}");
    }
    fixture.finish();
}

/// Each card that paints in `before` stands in `now` where it stood.
#[track_caller]
fn stand_still(before: &BridgeAlbumGridFrame, now: &BridgeAlbumGridFrame, when: &str) {
    for (name, card) in before.view.items.iter().filter(|(_, card)| card.opacity > 0.) {
        assert_eq!(now.view.items.get(name), Some(card), "{when} moves {name}");
    }
}

/// The frame checks find a card drawn off its path.
#[gpui::test]
async fn a_card_off_its_place_fails(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    let before = fixture.shown();
    toggle(&mut fixture, true);
    let mut frames = fixture.motion();
    let after = frames.last().unwrap().clone();
    let shares = shares(BridgeSpring::Pane, frames.len());
    holds(motion_frame_checks::items_follow_path(
        &views(&frames),
        &before.view,
        &after.view,
        &shares,
    ));
    // The check follows the cards that the first frame and the last one both have.
    let followed = before.view.items.keys().find(|name| after.view.items.contains_key(*name));
    let followed = followed.expect("a card stays");
    frames[5].view.items.get_mut(followed).expect("the frame draws it").rect.left += 24.;
    assert!(!motion_frame_checks::items_follow_path(
        &views(&frames),
        &before.view,
        &after.view,
        &shares
    )
    .is_empty());
    fixture.finish();
}

/// A section that moves nothing itself is as wide as the pane leaves it on each frame.
#[gpui::test]
async fn fills_slide(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.show_parts(|parts| parts.other_section_shown = true);
    fixture.each_motion_frame(|_| {});
    toggle(&mut fixture, true);
    let widths = fixture.each_motion_frame(|fixture| {
        let section = bounds(fixture, "other-section");
        assert_eq!(section.right(), bounds(fixture, "side-pane").left());
        section.size.width
    });
    assert!(widths.windows(3).any(|three| three[0] > three[1] && three[1] > three[2]));
    assert_eq!(*widths.last().unwrap(), px(WIDE.0 - 420.));
    fixture.finish();
}

/// A toggle while the pane moves turns the pane and each card from where it stands.
async fn turns_in(size: (f32, f32)) {
    let mut fixture = main_window(size, 60).await;
    toggle(&mut fixture, true);
    for _ in 0..4 {
        fixture.frame();
    }
    let partway = fixture.shown();
    let pane = bounds(&mut fixture, "side-pane");
    toggle(&mut fixture, false);
    stand_still(&partway, &fixture.shown(), "the turn's first draw");
    assert_eq!(bounds(&mut fixture, "side-pane"), pane);
    let mut before = partway;
    for frame in fixture.motion() {
        for (name, card) in &frame.view.items {
            let Some(was) = before.view.items.get(name) else { continue };
            // A card that changes rows crosses the window in the spring's time, at most
            // 250 points a frame.
            let moved = was.rect.distance(card.rect);
            assert!(moved <= 250., "{name} moved {moved} points in a frame");
        }
        before = frame;
    }
    assert!(fixture.bounds("side-pane").is_none(), "a closed pane leaves the window");
    fixture.finish();
}

mod a_toggle_while_the_pane_moves {
    use super::*;

    in_both_windows! {
        turns_from_where_it_stands: turns_in();
    }
}

/// Each toggle, open and closed, draws each frame once, within the motion's limits.
async fn toggles_within_limits(display: Display) {
    let mut fixture = main_window(WIDE, display.hz).await;
    for open in [true, false] {
        let interaction = "Toggle the side pane of the main window";
        let frames = motion(&mut fixture, display, display.pane, interaction, |fixture| {
            toggle(fixture, open);
        });
        assert_on_a_spring(frames, display, interaction);
    }
    fixture.finish();
}

#[gpui::test]
async fn a_toggle_draws_within_its_limits(_cx: &mut TestAppContext) {
    toggles_within_limits(SIXTY).await;
}

#[gpui::test]
async fn a_toggle_draws_within_its_limits_at_120_hz(_cx: &mut TestAppContext) {
    toggles_within_limits(ONE_HUNDRED_TWENTY).await;
}

/// A change of section while the pane moves shows the new section at the width the pane
/// leaves it, and the old one takes no pointer while it fades.
#[gpui::test]
async fn a_change_of_section_during_the_motion(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    toggle(&mut fixture, true);
    for _ in 0..3 {
        fixture.frame();
    }
    let card = fixture.rows()[0][0];
    fixture.show_parts(|parts| parts.other_section_shown = true);
    assert!(fixture.bounds(card).is_some(), "the section that leaves still shows");
    fixture.click(card);
    assert_eq!(fixture.open_album(), None, "the section that leaves takes no pointer");
    let clicks = fixture.read_parts(|parts, cx| parts.other_section.read(cx).clicks);
    assert_eq!(clicks, 1);
    fixture.each_motion_frame(|_| {});
    assert!(fixture.bounds(card).is_none(), "the section that left is gone");
    let section = bounds(&mut fixture, "other-section");
    assert_eq!(section.size.width, px(WIDE.0 - 420.));
    fixture.finish();
}

/// With reduced motion, the pane and the cards stand at their places at once.
#[gpui::test]
async fn reduced_motion_shows_the_end_at_once(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.reduce_motion();
    toggle(&mut fixture, true);
    let first = fixture.shown();
    assert_eq!(bounds(&mut fixture, "side-pane").right(), px(WIDE.0));
    assert!(first_column(&first) < 100.);
    for frame in fixture.motion() {
        assert_eq!(frame.view.items, first.view.items);
    }
    fixture.finish();
}
