use gpui::{Pixels, TestAppContext};

use crate::grid_fixture::{scroll_budget, Albums, GridFixture, WIDTH};

fn top_of(fixture: &mut GridFixture, card: &'static str) -> Pixels {
    fixture.bounds(card).unwrap_or_else(|| panic!("no card {card}")).origin.y
}

/// The card on top stays where it stands when the columns change, and a width
/// that crosses back puts it there again.
#[gpui::test]
async fn column_change_keeps_top_slot(_cx: &mut TestAppContext) {
    // Album 7 starts a row in three columns and in two.
    const TOP: &str = "album-card-album-7-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.within(scroll_budget(), |fixture| fixture.scroll(700.));
    let before = top_of(&mut fixture, TOP);
    assert!(before < Pixels::ZERO, "the card's row is on top");
    fixture.change_columns(560.);
    assert_eq!(top_of(&mut fixture, TOP), before);
    fixture.change_columns(WIDTH);
    assert_eq!(top_of(&mut fixture, TOP), before);
    fixture.finish();
}
