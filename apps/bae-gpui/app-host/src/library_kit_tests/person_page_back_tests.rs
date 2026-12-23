use bae_gpui_bae_kit::BridgePersonSectionKind;
use bae_gpui_library_kit::{LibraryBackTarget, PersonSeeAll};
use bae_gpui_services::ui_store::{
    LibraryBrowserMode::{self, Albums, Artists, Composers},
    LibraryPage,
};
use gpui::TestAppContext;

use super::Browse;

fn back_target(
    browse: &Browse,
    mode: LibraryBrowserMode,
    cx: &TestAppContext,
) -> Option<LibraryBackTarget> {
    browse.session().read_with(cx, |session, cx| session.back_target(mode, cx))
}

fn go_back(browse: &Browse, mode: LibraryBrowserMode, cx: &mut TestAppContext) {
    browse.session().update(cx, |session, cx| {
        let step = session.back_step(mode, cx).expect("Back has a step");
        session.go_back(step, cx);
    });
}

fn select_artist(browse: &Browse, person_id: &str, cx: &mut TestAppContext) {
    browse.session().update(cx, |session, cx| session.select_artist(person_id.into(), cx));
}

fn open_see_all(browse: &Browse, section: BridgePersonSectionKind, cx: &mut TestAppContext) {
    let see_all = PersonSeeAll {
        person_id: "artist-1".into(),
        person_name: "Name of artist-1".into(),
        section,
    };
    browse.session().update(cx, |session, cx| session.open_see_all(see_all, cx));
}

fn see_all_is_open(browse: &Browse, cx: &TestAppContext) -> bool {
    browse.session().read_with(cx, |session, _| session.see_all().is_some())
}

fn selected_artist(browse: &Browse, cx: &TestAppContext) -> Option<String> {
    browse.session().read_with(cx, |session, _| session.selected_artist_id().map(str::to_owned))
}

fn open_person(browse: &Browse, person_id: &str, cx: &mut TestAppContext) {
    browse.ui.update(cx, |ui, cx| ui.open_person(person_id.into(), cx));
}

fn open_work(browse: &Browse, work_id: &str, cx: &mut TestAppContext) {
    browse.ui.update(cx, |ui, cx| ui.open_work(work_id.into(), cx));
}

fn pages(browse: &Browse, cx: &TestAppContext) -> Vec<LibraryPage> {
    browse.ui.read_with(cx, |ui, _| ui.library_pages().to_vec())
}

fn person(id: &str) -> LibraryPage {
    LibraryPage::Person(id.into())
}

fn see_all_target() -> Option<LibraryBackTarget> {
    Some(LibraryBackTarget::SeeAll { person_name: "Name of artist-1".into() })
}

#[gpui::test]
fn artist_page_goes_back_to_list(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    assert_eq!(back_target(&browse, Artists, cx), None);

    select_artist(&browse, "artist-1", cx);
    assert_eq!(back_target(&browse, Artists, cx), Some(LibraryBackTarget::View(Artists)));

    go_back(&browse, Artists, cx);
    assert_eq!(selected_artist(&browse, cx), None);
    assert_eq!(back_target(&browse, Artists, cx), None);
}

#[gpui::test]
fn composer_page_goes_back_to_list(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    browse.session().update(cx, |session, cx| session.select_composer("composer-1".into(), cx));
    assert_eq!(back_target(&browse, Composers, cx), Some(LibraryBackTarget::View(Composers)));

    go_back(&browse, Composers, cx);
    let composer = browse
        .session()
        .read_with(cx, |session, _| session.selected_composer_id().map(str::to_owned));
    assert_eq!(composer, None);
}

#[gpui::test]
fn see_all_goes_back_to_page(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    select_artist(&browse, "artist-1", cx);
    open_see_all(&browse, BridgePersonSectionKind::Albums, cx);
    assert_eq!(back_target(&browse, Artists, cx), see_all_target());

    go_back(&browse, Artists, cx);
    assert!(!see_all_is_open(&browse, cx));
    assert_eq!(selected_artist(&browse, cx).as_deref(), Some("artist-1"));
    assert_eq!(back_target(&browse, Artists, cx), Some(LibraryBackTarget::View(Artists)));
}

#[gpui::test]
fn albums_view_has_no_back(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    select_artist(&browse, "artist-1", cx);
    open_see_all(&browse, BridgePersonSectionKind::Albums, cx);

    assert_eq!(back_target(&browse, Albums, cx), None);
    assert_eq!(browse.session().read_with(cx, |session, cx| session.back_step(Albums, cx)), None);
    assert!(see_all_is_open(&browse, cx));
}

#[gpui::test]
fn selecting_another_person_closes_see_all(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    select_artist(&browse, "artist-1", cx);
    open_see_all(&browse, BridgePersonSectionKind::Works, cx);

    select_artist(&browse, "artist-2", cx);

    assert!(!see_all_is_open(&browse, cx));
}

#[gpui::test]
fn page_over_albums_goes_back_to_albums(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    open_person(&browse, "artist-1", cx);
    assert_eq!(back_target(&browse, Albums, cx), Some(LibraryBackTarget::View(Albums)));

    go_back(&browse, Albums, cx);
    assert_eq!(pages(&browse, cx), []);
    assert_eq!(back_target(&browse, Albums, cx), None);
}

#[gpui::test]
fn page_over_an_album_goes_back_to_the_album(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    browse.ui.update(cx, |ui, cx| ui.select_album(Some("album-1".into()), cx));
    open_person(&browse, "artist-1", cx);

    assert_eq!(back_target(&browse, Albums, cx), Some(LibraryBackTarget::Album("album-1".into())));
}

#[gpui::test]
fn page_over_a_page_goes_back_to_the_page(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    open_person(&browse, "artist-1", cx);
    open_work(&browse, "work-1", cx);
    assert_eq!(back_target(&browse, Albums, cx), Some(LibraryBackTarget::Page(person("artist-1"))));

    go_back(&browse, Albums, cx);
    assert_eq!(pages(&browse, cx), [person("artist-1")]);
    assert_eq!(back_target(&browse, Albums, cx), Some(LibraryBackTarget::View(Albums)));
}

#[gpui::test]
fn page_over_a_picked_person_goes_back_to_the_person(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    browse.ui.update(cx, |ui, cx| ui.set_library_browser_mode(Artists, cx));
    select_artist(&browse, "artist-1", cx);
    open_work(&browse, "work-1", cx);

    assert_eq!(
        back_target(&browse, Artists, cx),
        Some(LibraryBackTarget::Page(person("artist-1")))
    );
    go_back(&browse, Artists, cx);
    assert_eq!(selected_artist(&browse, cx).as_deref(), Some("artist-1"));
    assert_eq!(back_target(&browse, Artists, cx), Some(LibraryBackTarget::View(Artists)));
}

#[gpui::test]
fn see_all_over_a_page_goes_back_to_the_page(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    open_person(&browse, "artist-1", cx);
    open_see_all(&browse, BridgePersonSectionKind::Works, cx);
    assert_eq!(back_target(&browse, Albums, cx), see_all_target());

    go_back(&browse, Albums, cx);
    assert!(!see_all_is_open(&browse, cx));
    assert_eq!(pages(&browse, cx), [person("artist-1")]);
}
