//! The pages of people, and the menu of the person who uses the library.

use std::sync::Arc;

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::{BridgeLackedAlbumContent, BridgeLackedFailure, BridgeLackedWorkContent};
use bae_gpui_fake_core::{FakeAnswers, FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::{
    library::{
        self as fixture, lacked_album as lacked_fixture, lacked_work as lacked_work_fixture,
        people::{self as person_fixture, Person},
    },
    main_window::ALBUM,
};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::px;

use super::{choose_view, grid, playing, window};
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 24] = [
    shot("gpui.library.artists", artists),
    shot("gpui.library.artists.reading", artists_reading),
    shot("gpui.library.person.composer", composer),
    shot("gpui.library.person.band", band),
    shot("gpui.library.person.in-place", in_place),
    shot("gpui.library.person.long", long),
    shot("gpui.library.person.not-in-library", not_in_library),
    shot("gpui.library.person.lists-fetching", lists_fetching),
    shot("gpui.library.person.lists-unreachable", lists_unreachable),
    shot("gpui.library.person.no-record", no_record),
    shot("gpui.library.person.discogs-notice", discogs_notice),
    shot("gpui.library.person.lacked-album", lacked_album),
    shot("gpui.library.person.lacked-album-fetching", lacked_album_fetching),
    shot("gpui.library.person.lacked-album-unreachable", lacked_album_unreachable),
    shot("gpui.library.person.lacked-work", lacked_work),
    shot("gpui.library.person.lacked-work-fetching", lacked_work_fetching),
    shot("gpui.library.person.lacked-work-unreachable", lacked_work_unreachable),
    shot("gpui.library.person.link-ask", link_ask),
    shot("gpui.library.person.menu", menu),
    shot("gpui.library.person.merged", merged),
    shot("gpui.library.person.scrolled", scrolled),
    shot("gpui.library.avatar-menu", avatar_menu),
    shot("gpui.library.avatar-menu.no-cloud-home-asks", no_cloud_home_asks),
    shot("gpui.library.avatar-menu.no-cloud-home-sheet", no_cloud_home_sheet),
];

/// The page of `person`, opened from the list `view`, after `act`.
fn page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    view: &str,
    person: Person,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(person_fixture::library(&person));
    window(renderer, name, board, host, |hands| {
        choose_view(hands, view)?;
        hands.press(person.name)?;
        act(hands)
    })
}

fn artists(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::juno(), |_| Ok(()))
}

fn artists_reading(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let person = person_fixture::juno();
    let host = FakeBridgeHost::with_library(person_fixture::library(&person));
    window(r, name, board, host, |hands| {
        hands.host.line.never_answer("subscribe_person_head");
        choose_view(hands, "Artists")?;
        hands.press(person.name)
    })
}

fn composer(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Composers", person_fixture::ada(), |_| Ok(()))
}

fn band(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::quartet(), |_| Ok(()))
}

/// Leo Brandt's page, opened from the open album's Details in the album's place.
fn in_place(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = person_fixture::credited_in_details();
    window(r, name, board, host, |hands| {
        hands.press(ALBUM)?;
        hands.press("Details")?;
        // The sheet names him with a work he wrote before the credit for his mastering.
        hands.press_last("Leo Brandt")
    })
}

fn long(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::mara(), |_| Ok(()))
}

fn not_in_library(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::odile(), |_| Ok(()))
}

fn lists_fetching(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::odile_fetching(), |_| Ok(()))
}

fn lists_unreachable(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::odile_unreachable(), |_| Ok(()))
}

fn no_record(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::tomas_unrecorded(), |_| Ok(()))
}

fn discogs_notice(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::odile_from_discogs(), |_| Ok(()))
}

/// The window with the page of *Lantern Year*, which the library lacks, showing `content`, over
/// Odile Fen's in the Artists view.
fn lacked_page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    content: BridgeLackedAlbumContent,
) -> gpui::Result<CapturedShot> {
    let person = person_fixture::odile();
    let mut library = person_fixture::library(&person);
    let mut pages = FakeAnswers::default();
    let page = lacked_fixture::lantern_year(content);
    pages.set("Lantern Year".into(), vec![Ok(Some(page))]);
    library.albums.lacked_albums = Arc::new(pages);
    lacked_fixture::answer_pictures(&library);
    window(renderer, name, board, FakeBridgeHost::with_library(library), |hands| {
        choose_view(hands, "Artists")?;
        hands.press(person.name)?;
        // Its tile is below the fold of the short boards.
        hands.scroll("From Wikipedia", px(300.))?;
        hands.press("Lantern Year, 1968, Not in your library")
    })
}

fn lacked_album(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    lacked_page(r, name, board, lacked_fixture::kept())
}

fn lacked_album_fetching(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let content = BridgeLackedAlbumContent::Fetching { credit: Some("Odile Fen".into()) };
    lacked_page(r, name, board, content)
}

fn lacked_album_unreachable(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let content = BridgeLackedAlbumContent::Unread {
        credit: Some("Odile Fen".into()),
        catalog: "MusicBrainz".into(),
        failure: BridgeLackedFailure::Unreachable,
    };
    lacked_page(r, name, board, content)
}

/// The window with the page of *Second Harbor*, which the library lacks, showing `content`,
/// over Odile Fen's in the Artists view.
fn lacked_work_page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    content: BridgeLackedWorkContent,
) -> gpui::Result<CapturedShot> {
    let person = person_fixture::odile();
    let mut library = person_fixture::library(&person);
    let mut pages = FakeAnswers::default();
    let page = lacked_work_fixture::second_harbor(content);
    pages.set("Second Harbor".into(), vec![Ok(Some(page))]);
    let people = Arc::get_mut(&mut library.people).expect("the library is not shared yet");
    people.lacked_works = Arc::new(pages);
    lacked_work_fixture::answer_pictures(&library);
    window(renderer, name, board, FakeBridgeHost::with_library(library), |hands| {
        choose_view(hands, "Artists")?;
        hands.press(person.name)?;
        // Its row is below the fold of the short boards.
        hands.scroll("From Wikipedia", px(700.))?;
        hands.press("Second Harbor, Odile Fen, Not in your library")
    })
}

fn lacked_work(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    lacked_work_page(r, name, board, lacked_work_fixture::kept())
}

fn lacked_work_fetching(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    lacked_work_page(r, name, board, BridgeLackedWorkContent::Fetching)
}

fn lacked_work_unreachable(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let content = BridgeLackedWorkContent::Unread { failure: BridgeLackedFailure::Unreachable };
    lacked_work_page(r, name, board, content)
}

fn link_ask(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::juno(), |hands| hands.press("Website"))
}

fn menu(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let person = person_fixture::juno_without_sections();
    page(r, name, board, "Artists", person, |hands| hands.press("More"))
}

fn merged(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::mara_merged(), |_| Ok(()))
}

fn scrolled(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(r, name, board, "Artists", person_fixture::juno(), |hands| {
        hands.scroll("From Wikipedia", px(426.))
    })
}

/// The window over `library` after the person's menu opened and `act`.
fn person_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    playing(renderer, name, board, library, |hands| {
        hands.press("Your menu")?;
        act(hands)
    })
}

fn avatar_menu(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::on_dropbox(grid());
    person_menu(r, name, board, library, |hands| hands.hover("Playlists"))
}

fn no_cloud_home_asks(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    person_menu(r, name, board, grid(), |hands| hands.hover("Add device…"))
}

fn no_cloud_home_sheet(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    person_menu(r, name, board, grid(), |hands| hands.press("Add device…"))
}
