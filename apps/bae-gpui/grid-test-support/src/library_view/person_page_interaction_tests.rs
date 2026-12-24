//! A person's page opened in place in the Library, and Back from it.

use bae_gpui_app_host::people_fixtures::{fixtures, list_key, section, PERSON};
use bae_gpui_bae_kit::{BridgePeopleListRows, BridgePersonSectionKind};
use bae_gpui_work_budgets::library_press;
use gpui::TestAppContext;

use super::stage::{numbered_album, Fixture, LibraryStage};

/// The page of a person with ten albums, four of them shown, opened in place.
async fn person_page(cx: &mut TestAppContext) -> LibraryStage {
    let kind = BridgePersonSectionKind::Albums;
    let mut people = fixtures(vec![section(kind.clone(), 10, 4)], Vec::new());
    let rows = (1..=10).map(numbered_album).collect();
    people.lists.set(list_key(kind), vec![Ok(BridgePeopleListRows::Albums { rows })]);
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_person(PERSON.into(), cx)));
    stage
}

#[gpui::test]
async fn back_from_opened_page_shows_the_grid(cx: &mut TestAppContext) {
    let mut stage = person_page(cx).await;
    assert!(stage.paints("Person Name"), "{:?}", stage.words());
    assert!(!stage.shows("album-card-album-40-"));

    stage.within(library_press("Back from a page to the grid", 2), |stage| {
        stage.click("library-back");
    });

    assert!(stage.shows("album-card-album-40-"), "{:?}", stage.words());
    assert!(!stage.shows("library-back"));
    stage.close();
}

#[gpui::test]
async fn album_of_the_section_opens(cx: &mut TestAppContext) {
    let mut stage = person_page(cx).await;

    stage.within(library_press("Open an album of a person's section", 12), |stage| {
        stage.click_named_opening("Album 01");
        stage.answer_album_page(1);
    });

    assert!(stage.paints("Album 1 Track 1-01"), "{:?}", stage.words());
    stage.close();
}
