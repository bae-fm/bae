//! The panel stays at the top of its row as it opens and closes.

use bae_gpui_bae_kit::frame_checks;
use gpui::{px, TestAppContext};

use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::holds,
};

/// The space between a card and the detail under it.
const DETAIL_GAP: f32 = 16.;

#[gpui::test]
async fn panel_stays_at_the_top_of_its_row_as_it_opens_and_closes(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-1-";
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    // More tracks than the view has room for, so the panel is taller than what shows of the grid.
    fixture.list_tracks(16);
    fixture.allow_motion();
    let top = fixture.bounds(CARD).expect("the card is in view").bottom() + px(DETAIL_GAP);
    fixture.click_to_first_draw(CARD);
    let opening = fixture.shown();
    let panel = fixture.bounds("album-detail").expect("the panel shows");
    assert!((panel.origin.y - top).abs() <= px(1.), "the panel is at {}", panel.origin.y);
    let frames = fixture.motion();
    let open = frames.last().expect("the spring has frames");
    let height = open.detail.expect("the panel is open").height;
    assert!(
        height > open.view.view_height,
        "{height} fits in the view of {}",
        open.view.view_height
    );
    holds(frame_checks::detail_stays(&frames, &opening, open));
    fixture.click_to_first_draw(CARD);
    let first = fixture.shown();
    let frames = fixture.motion();
    let closed = frames.last().expect("the spring has frames");
    holds(frame_checks::detail_stays(&[first], open, closed));
    // The panel shows until it has closed, and then not again.
    let closing = frames.iter().take_while(|frame| frame.closing.is_some()).count();
    assert!(closing > 3, "{closing} frames show the panel on its way shut");
    holds(frame_checks::detail_stays(&frames[..closing], open, closed));
    assert!(frames[closing..].iter().all(|frame| frame.closing.is_none()));
    fixture.finish();
}
