//! The sheet that links a person to a MusicBrainz record, over their editor.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fixtures::library::{
    people as person_fixture,
    person_sheets::{EditorBoard, SearchAnswer, EDITOR},
};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::person_editor::editor;
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 2] = [
    shot("gpui.library.person.link", found),
    shot("gpui.library.person.link-musicbrainz-busy", search_busy),
];

/// The Link sheet over the editor in the state `board`, after `act`.
fn link_sheet(
    r: &ShotRenderer,
    name: &str,
    size: BoardSize,
    board: EditorBoard,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    editor(r, name, size, person_fixture::juno(), board, |hands| {
        hands.press("Link MusicBrainz…")?;
        act(hands)
    })
}

fn found(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    link_sheet(r, name, size, EDITOR, |_| Ok(()))
}

fn search_busy(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    let board = EditorBoard { search: SearchAnswer::MusicBrainzBusy, ..EDITOR };
    link_sheet(r, name, size, board, |_| Ok(()))
}
