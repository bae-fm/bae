//! What each frame paints as a detail opens and closes: each card in view with its album's
//! picture as large as the card leaves it, and the panel inside its slot, above the row
//! below it, around content that keeps one height.

use bae_gpui_bae_kit::{frame_checks, motion_frame_checks};
use gpui::{px, TestAppContext};

use crate::{
    grid_fixture::{spring_closing_budget, spring_opening_budget, Albums, GridFixture},
    grid_motion_frame::{covers_keep_their_size_and_picture, holds, in_both_windows, views},
    test_detail::DETAIL_HEIGHT,
};

in_both_windows! {
    detail: opens_and_closes();
}

async fn opens_and_closes(size: (f32, f32)) {
    let mut fixture = GridFixture::open(Albums::covered(40)).await;
    fixture.resize(size.0, size.1);
    fixture.scroll_to_the_middle();
    fixture.decode_covers();
    fixture.allow_motion();
    let rest = fixture.shown();
    let card = fixture.rows_of(&rest)[0][0];
    let content = GridFixture::detail_of(card);
    for budget in [
        spring_opening_budget("Open a detail on the spring"),
        spring_closing_budget("Close a detail on the spring"),
    ] {
        fixture.within(budget, |fixture| {
            fixture.click_to_first_draw(card);
            let (drawn, heights): (Vec<_>, Vec<_>) = fixture
                .each_motion_frame(|fixture| {
                    let height = fixture.bounds(content).map(|content| content.size.height);
                    ((fixture.shown(), fixture.pictures()), height)
                })
                .into_iter()
                .unzip();
            let (frames, pictures): (Vec<_>, Vec<_>) = drawn.into_iter().unzip();
            holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
            for (frame, pictures) in frames.iter().zip(&pictures) {
                holds(covers_keep_their_size_and_picture(frame, pictures));
            }
            for (number, (frame, height)) in frames.iter().zip(heights).enumerate() {
                if frame.detail.or(frame.closing).is_some_and(|panel| panel.height > 0.) {
                    assert_eq!(height, Some(px(DETAIL_HEIGHT)), "content in frame {number}");
                }
            }
            holds(motion_frame_checks::items_paint(&views(&frames), &rest.view));
            holds(frame_checks::detail_moves_its_height(&frames, f64::from(DETAIL_HEIGHT)));
            holds(frame_checks::rows_follow_detail(&frames));
        });
    }
    fixture.finish();
}
