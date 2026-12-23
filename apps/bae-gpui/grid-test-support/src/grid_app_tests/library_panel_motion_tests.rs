//! The panel stays at the top of its row as it opens and closes.

use gpui::{px, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture};

/// The space between a card and the detail under it.
const DETAIL_GAP: f32 = 16.;

#[gpui::test]
async fn panel_stays_at_the_top_of_its_row_as_it_opens_and_closes(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-1-";
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.allow_motion();
    let top = fixture.bounds(CARD).expect("the card is in view").bottom() + px(DETAIL_GAP);
    let stays = |panel: &Option<gpui::Bounds<gpui::Pixels>>| {
        let panel = panel.expect("the panel shows");
        assert!((panel.origin.y - top).abs() <= px(1.), "the panel is at {}", panel.origin.y);
    };
    fixture.click_to_first_draw(CARD);
    stays(&fixture.bounds("album-detail"));
    for frame in fixture.motion_frames(&["album-detail"]) {
        stays(&frame[0]);
    }
    fixture.click_to_first_draw(CARD);
    stays(&fixture.bounds("album-detail-closing"));
    let frames = fixture.motion_frames(&["album-detail-closing"]);
    // The panel shows until it has closed, and then not again.
    let closing = frames.iter().take_while(|frame| frame[0].is_some()).count();
    assert!(closing > 3, "{closing} frames show the panel on its way shut");
    frames[..closing].iter().for_each(|frame| stays(&frame[0]));
    assert!(frames[closing..].iter().all(|frame| frame[0].is_none()));
    fixture.finish();
}
