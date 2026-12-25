//! While the system reduces motion, the grid shows each new place at once.

use gpui::{px, TestAppContext};

use crate::{
    grid_fixture::{columns_budget, height_of, opening_budget, press_budget, Albums, GridFixture},
    grid_window::WIDTH,
    test_detail::DETAIL_HEIGHT,
};

const FIRST: &str = "album-card-album-1-";
/// The last card of the first row in three columns.
const LAST_OF_ROW: &str = "album-card-album-3-";

/// The grid over nine albums, on a system that reduces motion.
async fn open_reducing_motion() -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(9)).await;
    fixture.reduce_motion();
    fixture
}

/// Check that no frame from now on moves what `controls` cover or draws the window again.
fn rests(fixture: &mut GridFixture, controls: &[&'static str]) {
    let shown = fixture.covered(controls);
    fixture.work();
    let frames = fixture.motion_frames(controls);
    assert!(frames.iter().all(|frame| *frame == shown), "{shown:?} then {frames:?}");
    let work = fixture.work();
    assert!(work.values().all(|work| work.draws == 0 && work.callbacks == 0), "{work:?}");
}

#[gpui::test]
async fn a_detail_opens_at_once(_cx: &mut TestAppContext) {
    let mut fixture = open_reducing_motion().await;
    fixture.within(opening_budget("Press a card"), |fixture| fixture.click_to_first_draw(FIRST));
    assert_eq!(height_of(fixture.bounds("album-detail")), px(DETAIL_HEIGHT));
    rests(&mut fixture, &[FIRST, "album-detail"]);
    fixture.finish();
}

#[gpui::test]
async fn a_detail_closes_at_once(_cx: &mut TestAppContext) {
    let mut fixture = open_reducing_motion().await;
    fixture.click(FIRST);
    fixture.within(press_budget("Press the open card"), |fixture| {
        fixture.click_to_first_draw(FIRST);
    });
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.bounds("album-detail-closing"), None);
    rests(&mut fixture, &[FIRST, "album-detail", "album-detail-closing"]);
    fixture.finish();
}

#[gpui::test]
async fn a_column_change_shows_at_once(_cx: &mut TestAppContext) {
    let mut fixture = open_reducing_motion().await;
    let cards = [FIRST, LAST_OF_ROW];
    let mut first_draw = Vec::new();
    fixture.within(columns_budget(), |fixture| {
        fixture.resize_to_first_draw(WIDTH - 300.);
        first_draw = fixture.covered(&cards);
        fixture.answer_before_any_frame();
    });
    // A column fewer puts the first row's last card in the next row.
    assert!(fixture.top_of(LAST_OF_ROW) > fixture.top_of(FIRST));
    assert_eq!(fixture.covered(&cards), first_draw);
    rests(&mut fixture, &cards);
    fixture.finish();
}
