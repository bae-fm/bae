//! A person's page opened in place in the Library or picked beside a list of people, and Back
//! from it.

use std::sync::Arc;

use bae_gpui_app_host::people_fixtures::{add_person, head, list_key, section, works, PERSON};
use bae_gpui_bae_kit::{
    BridgeCreditLine, BridgeCreditedName, BridgeCreditsSection, BridgeDetailsWork,
    BridgeDurationClock, BridgeKeptLackedAlbum, BridgeKeptLackedWork, BridgeLackedAlbum,
    BridgeLackedAlbumContent, BridgeLackedItem, BridgeLackedTrack, BridgeLackedTrackGroup,
    BridgeLackedWork, BridgeLackedWorkContent, BridgeLackedWorkPart, BridgeListedAlbum,
    BridgeListedRows, BridgeListedSection, BridgeListedWork, BridgeMembershipDiscogsPages,
    BridgeOtherName, BridgePeopleListRows, BridgePersonHead, BridgePersonMember,
    BridgePersonSectionKind, BridgeWorkPage, BridgeWorksHeading,
};
use bae_gpui_fake_core::{FakeAnswers, FakePeopleFixtures, WholeRows};
use bae_gpui_services::ui_store::{LibraryBrowserMode, LibraryPage, UiStore};
use bae_gpui_work_budgets::{library_press, person_renamed};
use gpui::{Entity, TestAppContext};

use super::stage::{numbered_album, Fixture, LibraryStage};

/// A library with the page of `person_id`, named `name`, which has one `section` of `rows`.
fn people_with<R: WholeRows>(
    person_id: &str,
    name: &str,
    section: BridgeListedSection,
    rows: R,
) -> FakePeopleFixtures {
    let mut people = FakePeopleFixtures::default();
    let kind = section.kind.clone();
    add_person(&mut people, person_id, name, vec![section], Vec::new());
    people.set_section_list(person_id, &kind, vec![Ok(rows)]);
    people
}

/// A library with the page of a person with ten albums, four of them shown.
pub(super) fn people_with_albums(person_id: &str, name: &str) -> FakePeopleFixtures {
    let albums = section(BridgePersonSectionKind::Albums, 10, 4);
    let rows = (1..=10).map(|number| BridgeListedAlbum::Held { album: numbered_album(number) });
    let rows = BridgeListedRows::Albums { rows: rows.collect(), count: 10, discogs_page: None };
    people_with(person_id, name, albums, rows)
}

/// The page of a person with albums, opened in place.
async fn person_page(cx: &mut TestAppContext) -> LibraryStage {
    let people = people_with_albums(PERSON, "Person Name");
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_person(PERSON.into(), cx)));
    stage
}

/// The Library showing the list of `mode`, after a click on the row of `name` there.
async fn picked(
    people: FakePeopleFixtures,
    mode: LibraryBrowserMode,
    name: &str,
    cx: &mut TestAppContext,
) -> LibraryStage {
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    stage.show_mode(mode);
    stage.click_named(name);
    stage
}

/// The page of an album the library lacks, with one track.
fn lacked_album_page() -> BridgeLackedAlbum {
    let name = BridgeCreditedName { name: "Person Name".into(), join: None, link: None };
    let duration = BridgeDurationClock { negative: false, hours: None, minutes: 3, seconds: 20 };
    let track = BridgeLackedTrack {
        position: "1".into(),
        title: "Lacked Track".into(),
        artist_line: None,
        duration: Some(duration),
    };
    let album = BridgeKeptLackedAlbum {
        artist_line: BridgeCreditLine { names: vec![name] },
        discogs_page: None,
        track_groups: vec![BridgeLackedTrackGroup {
            heading: None,
            tracks: vec![track],
            second_column_start: None,
        }],
        sections: vec![BridgeCreditsSection::Works {
            heading: BridgeWorksHeading::Works,
            works: vec![
                performed("Held Work", BridgeWorkPage::Held { work_id: "held-work".into() }),
                performed("Lacked Work", BridgeWorkPage::Lacked { work_key: "lacked-work".into() }),
            ],
        }],
    };
    BridgeLackedAlbum {
        title: "Lacked Album".into(),
        year: Some(1975),
        cover_url: None,
        catalogs: Vec::new(),
        held_album_id: None,
        content: BridgeLackedAlbumContent::Kept { album },
    }
}

/// A work that the lacked album's track performs, whose row opens `page`.
fn performed(title: &str, page: BridgeWorkPage) -> BridgeDetailsWork {
    BridgeDetailsWork {
        work_id: title.into(),
        title: title.into(),
        depth: 0,
        page,
        composers: None,
        tracks: None,
    }
}

/// The page of a person who has one album that the library lacks, with that album's page
/// and the page of its lacked work.
async fn person_with_a_lacked_album(cx: &mut TestAppContext) -> (LibraryStage, Entity<UiStore>) {
    let albums = BridgeListedSection { held: 0, ..section(BridgePersonSectionKind::Albums, 1, 1) };
    let mut people = FakePeopleFixtures::default();
    add_person(&mut people, PERSON, "Person Name", vec![albums], Vec::new());
    let item = BridgeLackedItem {
        id: "lacked-album".into(),
        title: "Lacked Album".into(),
        year: Some(1975),
        credit: None,
        cover_url: None,
    };
    let rows = BridgeListedRows::Albums {
        rows: vec![BridgeListedAlbum::Lacked { item }],
        count: 1,
        discogs_page: None,
    };
    people.listed.set(list_key(BridgePersonSectionKind::Albums), vec![Ok(rows)]);
    let mut lacked_albums = FakeAnswers::default();
    lacked_albums.set("lacked-album".into(), vec![Ok(Some(lacked_album_page()))]);
    let mut lacked_works = FakeAnswers::default();
    lacked_works.set("lacked-work".into(), vec![Ok(Some(lacked_work_page()))]);
    people.lacked_works = Arc::new(lacked_works);
    let fixture = Fixture { people, lacked_albums, ..Fixture::default() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_person(PERSON.into(), cx)));

    (stage, ui)
}

#[gpui::test]
async fn a_lacked_album_opens_and_back_returns(cx: &mut TestAppContext) {
    let (mut stage, ui) = person_with_a_lacked_album(cx).await;

    stage.within(library_press("Open a lacked album's page", 3), |stage| {
        stage.click_named("Lacked Album, 1975, Not in your library");
    });

    assert!(stage.paints("Lacked Track"), "{:?}", stage.words());
    assert!(stage.paints("Not in your library"), "{:?}", stage.words());
    let shown = stage.window.visual.update(|_, cx| ui.read(cx).library_pages().last().cloned());
    assert_eq!(shown, Some(LibraryPage::LackedAlbum("lacked-album".into())));

    stage.within(library_press("Back from a lacked album's page", 6), |stage| {
        stage.click("library-back");
    });

    assert!(stage.paints("Person Name"), "{:?}", stage.words());
    assert!(!stage.paints("Lacked Track"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn a_lacked_albums_works_open_their_pages(cx: &mut TestAppContext) {
    let (mut stage, ui) = person_with_a_lacked_album(cx).await;
    stage.click_named("Lacked Album, 1975, Not in your library");
    let shown = |stage: &mut LibraryStage| {
        stage.window.visual.update(|_, cx| ui.read(cx).library_pages().last().cloned())
    };

    stage.within(library_press("Open a held work of a lacked album", 2), |stage| {
        stage.click_named("Held Work");
    });

    assert_eq!(shown(&mut stage), Some(LibraryPage::Work("held-work".into())));
    stage.click("library-back");

    stage.within(library_press("Open a lacked work of a lacked album", 3), |stage| {
        stage.click_named("Lacked Work");
    });

    assert_eq!(shown(&mut stage), Some(LibraryPage::LackedWork("lacked-work".into())));
    assert!(stage.paints("Lacked Part"), "{:?}", stage.words());
    stage.close();
}

/// The page of a work the library lacks, with a part the library holds and one it lacks.
fn lacked_work_page() -> BridgeLackedWork {
    let part =
        |title: &str, page| BridgeLackedWorkPart { page, title: title.into(), writers: None };
    let held = BridgeWorkPage::Held { work_id: "held-work".into() };
    let lacked = BridgeWorkPage::Lacked { work_key: "lacked-part".into() };
    let work = BridgeKeptLackedWork {
        work_type: Some("Suite".into()),
        writers: Vec::new(),
        parts: vec![part("Held Part", held), part("Lacked Part", lacked)],
    };
    BridgeLackedWork {
        title: "Lacked Work".into(),
        musicbrainz_url: "https://example.com/work".parse().expect("a fixed address parses"),
        held_work_id: None,
        content: BridgeLackedWorkContent::Kept { work },
    }
}

#[gpui::test]
async fn a_lacked_work_opens_and_back_returns(cx: &mut TestAppContext) {
    let works = BridgeListedSection { held: 0, ..section(BridgePersonSectionKind::Works, 1, 1) };
    let mut people = FakePeopleFixtures::default();
    add_person(&mut people, PERSON, "Person Name", vec![works], Vec::new());
    let item = BridgeLackedItem {
        id: "lacked-work".into(),
        title: "Lacked Work".into(),
        year: None,
        credit: None,
        cover_url: None,
    };
    let rows = BridgeListedRows::Works { rows: vec![BridgeListedWork::Lacked { item }], shown: 1 };
    people.listed.set(list_key(BridgePersonSectionKind::Works), vec![Ok(rows)]);
    let mut lacked_works = FakeAnswers::default();
    lacked_works.set("lacked-work".into(), vec![Ok(Some(lacked_work_page()))]);
    people.lacked_works = Arc::new(lacked_works);
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_person(PERSON.into(), cx)));

    stage.within(library_press("Open a lacked work's page", 3), |stage| {
        stage.click_named("Lacked Work, Not in your library");
    });

    assert!(stage.paints("Lacked Part"), "{:?}", stage.words());
    assert!(stage.paints("Not in your library"), "{:?}", stage.words());
    let shown = stage.window.visual.update(|_, cx| ui.read(cx).library_pages().last().cloned());
    assert_eq!(shown, Some(LibraryPage::LackedWork("lacked-work".into())));

    stage.within(library_press("Back from a lacked work's page", 6), |stage| {
        stage.click("library-back");
    });

    assert!(stage.paints("Person Name"), "{:?}", stage.words());
    assert!(!stage.paints("Lacked Part"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn a_lacked_works_parts_open_their_pages(cx: &mut TestAppContext) {
    let mut lacked_works = FakeAnswers::default();
    for work in ["lacked-work", "lacked-part"] {
        lacked_works.set(work.into(), vec![Ok(Some(lacked_work_page()))]);
    }
    let people = FakePeopleFixtures { lacked_works: Arc::new(lacked_works), ..Default::default() };
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_lacked_work("lacked-work".into(), cx)));
    let shown = |stage: &mut LibraryStage| {
        stage.window.visual.update(|_, cx| ui.read(cx).library_pages().last().cloned())
    };

    stage.within(library_press("Open a held part of a lacked work", 2), |stage| {
        stage.click_named("Held Part");
    });

    assert_eq!(shown(&mut stage), Some(LibraryPage::Work("held-work".into())));
    stage.click("library-back");

    stage.within(library_press("Open a lacked part of a lacked work", 3), |stage| {
        stage.click_named("Lacked Part");
    });

    assert_eq!(shown(&mut stage), Some(LibraryPage::LackedWork("lacked-part".into())));
    stage.close();
}

#[gpui::test]
async fn a_gained_album_opens_from_its_lacked_page(cx: &mut TestAppContext) {
    let gained = BridgeLackedAlbum { held_album_id: Some("album-1".into()), ..lacked_album_page() };
    let mut lacked_albums = FakeAnswers::default();
    lacked_albums.set("lacked-album".into(), vec![Ok(Some(gained))]);
    let mut stage = LibraryStage::open(Fixture { lacked_albums, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_lacked_album("lacked-album".into(), cx)));

    stage.within(library_press("View a gained album in the library", 6), |stage| {
        stage.click_named_opening("View in library");
        stage.answer_album_page(1);
    });

    assert!(stage.paints("Album 1 Track 1-01"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn a_gained_work_opens_from_its_lacked_page(cx: &mut TestAppContext) {
    let gained = BridgeLackedWork { held_work_id: Some("held-work".into()), ..lacked_work_page() };
    let mut lacked_works = FakeAnswers::default();
    lacked_works.set("lacked-work".into(), vec![Ok(Some(gained))]);
    let people = FakePeopleFixtures { lacked_works: Arc::new(lacked_works), ..Default::default() };
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_lacked_work("lacked-work".into(), cx)));

    stage.within(library_press("View a gained work in the library", 2), |stage| {
        stage.click_named("View in library");
    });

    let shown = stage.window.visual.update(|_, cx| ui.read(cx).library_pages().last().cloned());
    assert_eq!(shown, Some(LibraryPage::Work("held-work".into())));
    stage.close();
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
async fn picked_artist_in_the_library_shows_their_page(cx: &mut TestAppContext) {
    let people = people_with_albums("artist-2", "Artist 002");

    let mut stage = picked(people, LibraryBrowserMode::Artists, "Artist 002", cx).await;

    for words in ["Albums", "See all"] {
        assert!(stage.paints(words), "{words} is not in {:?}", stage.words());
    }
    stage.close();
}

#[gpui::test]
async fn picked_composer_in_the_library_shows_their_page(cx: &mut TestAppContext) {
    let section = section(BridgePersonSectionKind::Works, 3, 3);
    let people = people_with("composer-1", "Composer 001", section, works(3, 3, false));

    let mut stage = picked(people, LibraryBrowserMode::Composers, "Composer 001", cx).await;

    for words in ["Works", "Work Title 0"] {
        assert!(stage.paints(words), "{words} is not in {:?}", stage.words());
    }
    stage.close();
}

#[gpui::test]
async fn album_of_the_section_opens(cx: &mut TestAppContext) {
    let people = people_with_albums("artist-2", "Artist 002");
    let mut stage = picked(people, LibraryBrowserMode::Artists, "Artist 002", cx).await;

    stage.within(library_press("Open an album of a person's section", 12), |stage| {
        stage.click_named_opening("Album 01");
        stage.answer_album_page(1);
    });

    assert!(stage.paints("Album 1 Track 1-01"), "{:?}", stage.words());
    let ui = stage.browse.ui.clone();
    let mode = stage.window.visual.update(|_, cx| ui.read(cx).library_browser_mode());
    assert_eq!(mode, LibraryBrowserMode::Albums);
    stage.close();
}

/// A member whom the library holds by name alone: core hears that their page is open while it
/// shows, and the page shows what core saves meanwhile.
#[gpui::test]
async fn a_members_page_shows_what_downloads_while_open(cx: &mut TestAppContext) {
    let member = BridgePersonMember {
        person_id: "person-2".into(),
        name: "Second Name".into(),
        picture: None,
        instruments: Vec::new(),
    };
    let rows = BridgePeopleListRows::PersonMembers {
        rows: vec![member],
        count: 1,
        discogs_pages: BridgeMembershipDiscogsPages { person_page: None, see_all: None },
    };
    let members = section(BridgePersonSectionKind::Members, 1, 1);
    let mut people = people_with(PERSON, "Person Name", members, rows);
    add_person(&mut people, "person-2", "Second Name", Vec::new(), Vec::new());
    let mut stage = LibraryStage::open(Fixture { people, ..Fixture::default() }, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_person(PERSON.into(), cx)));
    assert_eq!(stage.calls("open_person_page"), [PERSON]);

    stage.within(library_press("Open a member's page", 5), |stage| {
        stage.click_named("Second Name");
    });

    assert_eq!(stage.calls("open_person_page"), [PERSON, "person-2"]);
    assert_eq!(stage.calls("close_person_page"), [PERSON]);
    let shows_the_name = |stage: &mut LibraryStage| {
        stage.words().iter().any(|words| words.contains("Downloaded Name"))
    };
    assert!(!shows_the_name(&mut stage), "{:?}", stage.words());
    let other = BridgeOtherName { key: "downloaded name".into(), name: "Downloaded Name".into() };
    let downloaded =
        BridgePersonHead { also_known_as: Some(vec![other]), ..head("person-2", "Second Name") };
    stage.within(person_renamed(), |stage| {
        stage.people.answer_head(downloaded);
        stage.settle();
    });
    assert!(shows_the_name(&mut stage), "{:?}", stage.words());

    stage.within(library_press("Back from a member's page", 5), |stage| {
        stage.click("library-back");
    });
    assert_eq!(stage.calls("close_person_page"), [PERSON, "person-2"]);
    stage.close();
}
