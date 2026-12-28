//! A person's page opened in place in the Library or picked beside a list of people, and Back
//! from it.

use std::sync::Arc;

use bae_gpui_app_host::people_fixtures::{add_person, head, list_key, section, works, PERSON};
use bae_gpui_bae_kit::{
    BridgeCreditLine, BridgeCreditedName, BridgeDurationClock, BridgeKeptLackedAlbum,
    BridgeKeptLackedWork, BridgeLackedAlbum, BridgeLackedAlbumContent, BridgeLackedItem,
    BridgeLackedTrack, BridgeLackedTrackGroup, BridgeLackedWork, BridgeLackedWorkContent,
    BridgeLackedWorkPart, BridgeListedAlbum, BridgeListedRows, BridgeListedSection,
    BridgeListedWork, BridgeMembershipDiscogsPages, BridgeOtherName, BridgePeopleListRows,
    BridgePersonHead, BridgePersonMember, BridgePersonSectionKind,
};
use bae_gpui_fake_core::{FakeAnswers, FakePeopleFixtures};
use bae_gpui_services::ui_store::{LibraryBrowserMode, LibraryPage};
use bae_gpui_work_budgets::{library_press, person_renamed};
use gpui::TestAppContext;

use super::stage::{numbered_album, Fixture, LibraryStage};

/// A library with the page of `person_id`, named `name`, which has one `section` of `rows`.
fn people_with(
    person_id: &str,
    name: &str,
    section: BridgeListedSection,
    rows: BridgePeopleListRows,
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
    let rows = (1..=10).map(numbered_album).collect();
    people_with(person_id, name, albums, BridgePeopleListRows::Albums { rows, count: 10 })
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
        sections: Vec::new(),
        lacked_works: Vec::new(),
    };
    BridgeLackedAlbum {
        title: "Lacked Album".into(),
        year: Some(1975),
        cover_url: None,
        catalogs: Vec::new(),
        content: BridgeLackedAlbumContent::Kept { album },
    }
}

#[gpui::test]
async fn a_lacked_album_opens_and_back_returns(cx: &mut TestAppContext) {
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
    let fixture = Fixture { people, lacked_albums, ..Fixture::default() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_person(PERSON.into(), cx)));

    stage.within(library_press("Open a lacked album's page", 5), |stage| {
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

/// The page of a work the library lacks, with one part.
fn lacked_work_page() -> BridgeLackedWork {
    let part = BridgeLackedWorkPart {
        work_id: "lacked-part".into(),
        held_work_id: None,
        title: "Lacked Part".into(),
        writers: None,
    };
    let work = BridgeKeptLackedWork {
        work_type: Some("Suite".into()),
        writers: Vec::new(),
        parts: vec![part],
    };
    BridgeLackedWork {
        title: "Lacked Work".into(),
        musicbrainz_url: "https://example.com/work".parse().expect("a fixed address parses"),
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

    stage.within(library_press("Open a lacked work's page", 5), |stage| {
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
