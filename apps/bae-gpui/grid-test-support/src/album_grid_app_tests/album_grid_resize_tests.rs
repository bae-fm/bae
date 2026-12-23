use gpui::{Pixels, TestAppContext};

use crate::grid_fixture::{scroll_budget, Albums, GridFixture, WIDTH};
use bae_gpui_work_budgets::WorkBudget;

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

/// A card that another column count moves starts where it stood and springs to
/// its new place, in the draws of one crossing at 60 Hz.
#[gpui::test]
async fn column_change_moves_the_cards_on_the_spring(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-4-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.allow_motion();
    let before = fixture.bounds(CARD).unwrap().origin;
    let budget = WorkBudget::discrete("Change the grid's columns on the spring")
        .allow_draws(34, "the resize, the list's rows and a draw on each frame of the spring");
    fixture.within(budget, |fixture| {
        fixture.resize_to_first_draw(560.);
        assert_eq!(fixture.bounds(CARD).unwrap().origin, before);
        fixture.settle();
    });
    assert_ne!(fixture.bounds(CARD).unwrap().origin, before);
    fixture.finish();
}

/// A width the side pane takes without another column count moves the cards on
/// the spring, and the same width from the window moves them at once.
#[gpui::test]
async fn side_pane_moves_the_cards_on_the_spring(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-2-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.allow_motion();
    let wide = fixture.bounds(CARD).unwrap();
    fixture.resize_to_first_draw(WIDTH - 40.);
    let narrow = fixture.bounds(CARD).unwrap();
    assert!(narrow.origin.x < wide.origin.x, "a window resize draws at once");
    fixture.settle();
    let budget = WorkBudget::discrete("Move the grid with the side pane")
        .allow_draws(28, "the pane's toggle, the resize and a draw on each frame of the spring");
    fixture.within(budget, |fixture| {
        fixture.move_with_pane();
        fixture.resize_to_first_draw(WIDTH);
        assert_eq!(fixture.bounds(CARD).unwrap(), narrow);
        fixture.settle();
    });
    assert_eq!(fixture.bounds(CARD).unwrap(), wide);
    fixture.finish();
}
