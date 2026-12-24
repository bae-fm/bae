//! What each frame paints as a detail opens and closes: each card in view, and
//! the panel inside its slot, above the row below it.

use bae_gpui_bae_kit::frame_checks;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{spring_closing_budget, spring_opening_budget, Albums, GridFixture},
    grid_motion_frame::{holds, in_both_windows, FAR},
    test_detail::DETAIL_HEIGHT,
};

in_both_windows! {
    detail: opens_and_closes();
}

async fn opens_and_closes(size: (f32, f32)) {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.resize(size.0, size.1);
    fixture.scroll(FAR);
    fixture.scroll(-f32::from(fixture.offset()) / 2.);
    fixture.allow_motion();
    let rest = fixture.shown();
    let card = fixture.rows_of(&rest)[0][0];
    for budget in [
        spring_opening_budget("Open a detail on the spring"),
        spring_closing_budget("Close a detail on the spring"),
    ] {
        fixture.within(budget, |fixture| {
            fixture.click_to_first_draw(card);
            let frames = fixture.motion();
            holds(frame_checks::cards_paint(&frames, &rest));
            holds(frame_checks::detail_moves_its_height(&frames, f64::from(DETAIL_HEIGHT)));
            holds(frame_checks::rows_follow_detail(&frames));
        });
    }
    fixture.finish();
}
