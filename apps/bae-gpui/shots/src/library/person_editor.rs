//! A person's editor, opened from their page, with the source menu of its bio.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::library::{
    people::{self as person_fixture, Person},
    person_sheets::{self as sheets, EditorBoard, MenuAnswers, EDITOR},
};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{choose_view, window};
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 7] = [
    shot("gpui.library.person-edit", plain),
    shot("gpui.library.person-edit.loading", loading),
    shot("gpui.library.person-edit.musicbrainz-busy", musicbrainz_busy),
    shot("gpui.library.person-edit.offline", offline),
    shot("gpui.library.person-edit.other-names", other_names),
    shot("gpui.library.person-edit.sources", sources),
    shot("gpui.library.person-edit.svenska", svenska),
];

/// The editor of `person` in the state `board`, over their page in the Artists view, after
/// `act`.
pub(super) fn editor(
    renderer: &ShotRenderer,
    name: &str,
    size: BoardSize,
    person: Person,
    board: EditorBoard,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(sheets::library(&person, board));
    window(renderer, name, size, host, |hands| {
        choose_view(hands, "Artists")?;
        hands.press(person.name)?;
        hands.press("More")?;
        hands.press("Edit…")?;
        act(hands)
    })
}

fn plain(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    editor(r, name, size, person_fixture::juno(), EDITOR, |_| Ok(()))
}

/// The bio's source menu open while the sources have answered it with `menus`.
fn bio_menu(
    r: &ShotRenderer,
    name: &str,
    size: BoardSize,
    menus: MenuAnswers,
) -> gpui::Result<CapturedShot> {
    let board = EditorBoard { menus, ..EDITOR };
    editor(r, name, size, person_fixture::juno(), board, |hands| hands.press_last("Wikipedia"))
}

fn loading(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    bio_menu(r, name, size, MenuAnswers::Asking)
}

fn musicbrainz_busy(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    bio_menu(r, name, size, MenuAnswers::MusicBrainzBusy)
}

fn offline(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    bio_menu(r, name, size, MenuAnswers::Offline)
}

fn sources(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    bio_menu(r, name, size, MenuAnswers::Answered)
}

fn other_names(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    let person = person_fixture::juno_with_other_names();
    editor(r, name, size, person, EDITOR, |_| Ok(()))
}

fn svenska(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    editor(r, name, size, person_fixture::juno(), EDITOR, |hands| hands.press("Svenska"))
}
