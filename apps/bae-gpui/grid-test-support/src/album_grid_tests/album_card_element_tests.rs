//! What a screen reader reads of a drawn card.

use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

#[gpui::test]
async fn a_card_that_cannot_play_here_describes_why(_cx: &mut TestAppContext) {
    let mut albums = Albums::flat(6);
    albums.flat[0].primary_release_unplayable = true;
    let mut fixture = GridFixture::open(albums).await;
    fixture.window.activate_accessibility();
    fixture.settle();
    let tree = fixture.window.tree();
    let element = format!("{:?}", gpui::ElementId::from("album-card-album-1-"));
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let card = nodes.values().find(|node| node["element_id"] == element.as_str());
    assert_eq!(card.expect("the card is read")["aria"]["description"], "Not on this device");
    fixture.finish();
}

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
