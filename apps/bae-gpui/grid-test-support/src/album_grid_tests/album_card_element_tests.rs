//! What a screen reader reads of a drawn card.

use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

#[gpui::test]
async fn changed_line_reads_its_new_words(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    // A card reads its lines once before the change.
    fixture.card_reads("album-card-album-1-");
    let mut albums = Albums::flat(6);
    albums.flat[0].album.title = "Glass Harbour Evenings".into();
    let budget = WorkBudget::discrete("Show a card's new title")
        .allow_draws(2, "the list's new rows and the card's new words");
    fixture.within(budget, |fixture| fixture.change(albums));
    let read = fixture.card_reads("album-card-album-1-");
    assert_eq!(read[0], ("Label".into(), "Glass Harbour Evenings".into()));
    fixture.finish();
}
