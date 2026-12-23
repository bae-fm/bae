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
    let stays = |frames: Vec<Vec<Option<gpui::Bounds<gpui::Pixels>>>>| {
        for panel in frames.into_iter().filter_map(|frame| frame[0]) {
            assert!((panel.origin.y - top).abs() <= px(1.), "the panel is at {}", panel.origin.y);
        }
    };
    fixture.click_to_first_draw(CARD);
    stays(vec![fixture.covered(&["album-detail"])]);
    stays(fixture.motion_frames(&["album-detail"]));
    fixture.click_to_first_draw(CARD);
    stays(vec![fixture.covered(&["album-detail-closing"])]);
    stays(fixture.motion_frames(&["album-detail-closing"]));
    fixture.finish();
}
