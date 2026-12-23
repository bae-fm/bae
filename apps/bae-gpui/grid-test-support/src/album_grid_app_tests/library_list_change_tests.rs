use bae_gpui_work_budgets::WorkBudget;
use gpui::{Pixels, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture};

/// Album 7 starts a row in three columns, and another order puts it in a row
/// further down.
const TOP: &str = "album-card-album-7-";

fn top_of(fixture: &mut GridFixture, id: &'static str) -> Pixels {
    fixture.bounds(id).unwrap_or_else(|| panic!("no {id}")).origin.y
}

fn resort_budget() -> WorkBudget {
    WorkBudget::discrete("Sort the albums the other way up").allow_draws(
        7,
        "the sort's save, the new reads, the list's count and rows, core's places of the cards \
         the grid follows and the rows at the positions the card on top moves to",
    )
}

#[gpui::test]
async fn sorting_in_the_middle(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(700.);
    let before = top_of(&mut fixture, TOP);
    fixture.within(resort_budget(), |fixture| fixture.reverse_sort());
    assert_eq!(top_of(&mut fixture, TOP), before);
    fixture.finish();
}

#[gpui::test]
async fn sorting_in_the_middle_with_a_detail_open(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(700.);
    fixture.click(TOP);
    let before = top_of(&mut fixture, TOP);
    let under = top_of(&mut fixture, "test-detail-album-7") - before;
    fixture.within(resort_budget(), |fixture| fixture.reverse_sort());
    assert_eq!(top_of(&mut fixture, TOP), before);
    assert_eq!(top_of(&mut fixture, "test-detail-album-7") - before, under);
    fixture.finish();
}
