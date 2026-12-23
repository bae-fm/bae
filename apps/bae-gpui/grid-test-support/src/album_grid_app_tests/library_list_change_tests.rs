use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

/// Album 7 starts a row in three columns, and another order puts it in a row
/// further down.
const TOP: &str = "album-card-album-7-";
/// The album listed after [`TOP`]'s, and before it once the order is reversed.
/// The two are in one row either way.
const NEXT: &str = "album-card-album-8-";

/// Whether the row of [`TOP`] shows [`NEXT`] before it.
fn next_leads(fixture: &mut GridFixture) -> bool {
    let mut left = |id| fixture.bounds(id).unwrap_or_else(|| panic!("no card {id}")).origin.x;
    left(NEXT) < left(TOP)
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
    let before = fixture.top_of(TOP);
    assert!(!next_leads(&mut fixture));
    fixture.within(resort_budget(), |fixture| fixture.reverse_sort());
    assert!(next_leads(&mut fixture));
    assert_eq!(fixture.top_of(TOP), before);
    fixture.finish();
}

#[gpui::test]
async fn sorting_in_the_middle_with_a_detail_open(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(700.);
    fixture.click(TOP);
    let before = fixture.top_of(TOP);
    let under = fixture.top_of("test-detail-album-7") - before;
    assert!(!next_leads(&mut fixture));
    fixture.within(resort_budget(), |fixture| fixture.reverse_sort());
    assert!(next_leads(&mut fixture));
    assert_eq!(fixture.top_of(TOP), before);
    assert_eq!(fixture.top_of("test-detail-album-7") - before, under);
    fixture.finish();
}
