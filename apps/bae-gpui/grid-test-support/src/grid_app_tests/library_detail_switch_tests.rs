//! Opening another album while a detail is open: the old detail closes and the
//! new one opens under the clicked card, on one spring.

use gpui::{px, Pixels, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture, DETAIL_HEIGHT};
use bae_gpui_work_budgets::WorkBudget;

/// The draws of a switch at 60 Hz: the press, core's place of the album and a
/// draw on each frame of the spring.
fn switch_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(38, "the press, core's place and a draw on each frame of the spring")
}

#[gpui::test]
async fn another_album_of_the_same_row_takes_the_slot(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(9)).await;
    fixture.click("album-card-album-1-");
    let open = fixture.bounds("album-detail").expect("a detail shows");
    fixture.allow_motion();
    fixture.within(switch_budget("Press the card beside the open one"), |fixture| {
        fixture.click_to_first_draw("album-card-album-2-");
        assert!(fixture.bounds("test-detail-album-2").is_some());
        for frame in fixture.motion_frames(&["album-detail", "album-detail-closing"]) {
            assert_eq!(frame, [Some(open), None]);
        }
    });
    fixture.finish();
}

#[gpui::test]
async fn another_row_closes_the_old_detail_while_the_new_one_opens(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(9)).await;
    // Both rows and either detail are in view.
    fixture.resize_height(1000.);
    fixture.click("album-card-album-4-");
    fixture.allow_motion();
    let clicked = fixture.bounds("album-card-album-1-").expect("album 1 is in view");
    let budget = switch_budget("Press a card of the row above the open one");
    fixture.within(budget, |fixture| {
        fixture.click_to_first_draw("album-card-album-1-");
        let controls = ["album-card-album-1-", "album-detail", "album-detail-closing"];
        let heights = |frame: &[Option<gpui::Bounds<Pixels>>]| {
            let height = |bounds: Option<gpui::Bounds<Pixels>>| {
                bounds.map_or(Pixels::ZERO, |bounds| bounds.size.height)
            };
            (height(frame[1]), height(frame[2]))
        };
        let first = fixture.covered(&controls);
        assert_eq!(heights(&first), (Pixels::ZERO, px(DETAIL_HEIGHT)));
        let frames = fixture.motion_frames(&controls);
        let mut on_the_way = 0;
        for frame in &frames {
            assert_eq!(frame[0], Some(clicked));
            let (opened, closed) = heights(frame);
            // One spring moves both, so the heights add up to one detail's, as
            // far as the two edges round and the spring passes its end.
            assert!((opened + closed - px(DETAIL_HEIGHT)).abs() <= px(2.), "{opened} {closed}");
            on_the_way += usize::from(opened > Pixels::ZERO && closed > Pixels::ZERO);
        }
        assert!(on_the_way > 3, "{on_the_way} frames show both on their way");
        let last = frames.last().expect("the spring has frames");
        assert_eq!(
            (last[1].map(|bounds| bounds.size.height), last[2]),
            (Some(px(DETAIL_HEIGHT)), None)
        );
    });
    fixture.finish();
}

#[gpui::test]
async fn old_detail_above_the_view_closes_there_and_only_the_opening_shows(
    _cx: &mut TestAppContext,
) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    // A detail opening under a card low in the view is in view.
    fixture.resize_height(900.);
    fixture.click("album-card-album-1-");
    fixture.scroll(1800.);
    assert!(fixture.bounds("album-detail").is_none());
    fixture.allow_motion();
    let clicked = "album-card-album-19-";
    let before = fixture.bounds(clicked).expect("album 19 is in view");
    fixture.within(switch_budget("Press a card far below the open one"), |fixture| {
        fixture.click_to_first_draw(clicked);
        for frame in fixture.motion_frames(&[clicked, "album-detail-closing"]) {
            assert_eq!(frame, [Some(before), None]);
        }
    });
    assert!(fixture.bounds("album-detail").is_some());
    fixture.finish();
}

#[gpui::test]
async fn a_detail_that_takes_a_fading_slot_is_as_faded_as_the_slot(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(9)).await;
    fixture.allow_motion();
    fixture.click_to_first_draw("album-card-album-1-");
    for _ in 0..4 {
        fixture.frame();
    }
    fixture.click_to_first_draw("album-card-album-2-");
    let (panel, view) = fixture.detail_opacities("test-detail-close-album-2");
    assert!(panel > 0. && panel < 1., "the slot is fading in: {panel}");
    assert_eq!(view, panel);
    fixture.pass_the_springs();
    fixture.frame();
    fixture.finish();
}
