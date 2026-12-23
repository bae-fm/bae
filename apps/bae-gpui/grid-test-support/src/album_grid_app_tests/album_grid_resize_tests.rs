use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, Pixels, TestAppContext};

use crate::grid_fixture::{scroll_budget, Albums, GridFixture, HEIGHT, WIDTH};

/// Resize the grid's window to `width` and hold the work to the resize's limit.
fn resize(fixture: &mut GridFixture, width: f32) {
    let budget = WorkBudget::discrete("Change the grid's columns")
        .allow_draws(3, "the resize's draws and the list's rows at the positions now in view");
    fixture.within(budget, |fixture| {
        fixture.window.resize(size(px(width), px(HEIGHT)));
        fixture.settle();
    });
}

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
    resize(&mut fixture, 560.);
    assert_eq!(top_of(&mut fixture, TOP), before);
    resize(&mut fixture, WIDTH);
    assert_eq!(top_of(&mut fixture, TOP), before);
    fixture.finish();
}
