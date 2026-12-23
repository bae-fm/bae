use gpui::{Pixels, TestAppContext};

use crate::grid_fixture::{scroll_budget, Albums, GridFixture, WIDTH};

/// The card on top stays where it stands when the columns change, and a width
/// that crosses back puts it there again.
#[gpui::test]
async fn column_change_keeps_top_slot(_cx: &mut TestAppContext) {
    // Album 7 starts a row in three columns and in two.
    const TOP: &str = "album-card-album-7-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.within(scroll_budget(), |fixture| fixture.scroll(700.));
    let before = fixture.top_of(TOP);
    assert!(before < Pixels::ZERO, "the card's row is on top");
    fixture.change_columns(560.);
    assert_eq!(fixture.top_of(TOP), before);
    fixture.change_columns(WIDTH);
    assert_eq!(fixture.top_of(TOP), before);
    fixture.finish();
}
