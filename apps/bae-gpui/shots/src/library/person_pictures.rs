//! A person's pictures sheet, over their editor.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fixtures::{
    board_picture_path,
    library::{
        people as person_fixture,
        person_sheets::{self as sheets, EditorBoard, EDITOR},
    },
    person_reads::{PicturesSample, Remote, SAMPLE},
};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::person_editor::editor;
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 6] = [
    shot("gpui.library.person-pictures", sources),
    shot("gpui.library.person-pictures.added", added),
    shot("gpui.library.person-pictures.fetching", fetching),
    shot("gpui.library.person-pictures.kept", kept),
    shot("gpui.library.person-pictures.musicbrainz-busy", musicbrainz_busy),
    shot("gpui.library.person-pictures.offline", offline),
];

/// What a tile of a kept picture is named.
const KEPT: &str = "Kept in your library";

/// Two kept pictures and every source's, of which the library keeps a copy of the third that
/// Discogs gives.
const COPIED: PicturesSample = PicturesSample { copied: Some((2, 3)), ..SAMPLE };

/// The pictures sheet over the editor in the state `board`, after `act`.
fn pictures_sheet(
    r: &ShotRenderer,
    name: &str,
    size: BoardSize,
    board: EditorBoard,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    editor(r, name, size, person_fixture::juno(), board, |hands| {
        hands.press("Browse sources…")?;
        act(hands)
    })
}

fn sources(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    let board = EditorBoard { pictures: COPIED, ..EDITOR };
    pictures_sheet(r, name, size, board, |hands| hands.press_button("Discogs", 0))
}

fn kept(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    let pictures = PicturesSample { discogs_copy: Some(2), ..COPIED };
    let board = EditorBoard { pictures, ..EDITOR };
    pictures_sheet(r, name, size, board, |hands| hands.press_button(KEPT, 1))
}

/// The sheet with the main picture picked while the sources are in the state `remote`.
fn waiting(
    r: &ShotRenderer,
    name: &str,
    size: BoardSize,
    remote: Remote,
) -> gpui::Result<CapturedShot> {
    let pictures = PicturesSample { remote, ..SAMPLE };
    let board = EditorBoard { pictures, ..EDITOR };
    pictures_sheet(r, name, size, board, |hands| hands.press_button(KEPT, 0))
}

fn fetching(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    waiting(r, name, size, Remote::Fetching)
}

fn musicbrainz_busy(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    waiting(r, name, size, Remote::Busy)
}

fn offline(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    waiting(r, name, size, Remote::Offline)
}

fn added(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    let pictures = PicturesSample { kept: 3, ..SAMPLE };
    let board = EditorBoard { pictures, adds_picture: true, ..EDITOR };
    pictures_sheet(r, name, size, board, |hands| {
        let person = person_fixture::juno();
        hands.choose_file(board_picture_path(person.name));
        hands.press("Add picture…")?;
        let kept = sheets::kept_after_adding(&person, board);
        hands.host.opened_library().people().answer_pictures(person.name, kept);
        hands.settle()?;
        hands.press_button(KEPT, 2)
    })
}
