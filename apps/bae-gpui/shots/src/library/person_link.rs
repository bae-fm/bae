//! The sheet that links a person to a MusicBrainz record, over their editor.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fixtures::library::{
    people as person_fixture,
    person_sheets::{EditorBoard, SearchAnswer, EDITOR},
};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::person_editor::editor;
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 3] = [
    shot("gpui.library.person.link", found),
    shot("gpui.library.person.link-musicbrainz-busy", search_busy),
    shot("gpui.library.person.linking-musicbrainz-busy", link_busy),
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

fn link_busy(r: &ShotRenderer, name: &str, size: BoardSize) -> gpui::Result<CapturedShot> {
    link_sheet(r, name, size, EDITOR, |hands| {
        // A click in the name drops its selection, which the field would keep unseen once
        // Link takes the focus.
        hands.press_last("Name")?;
        hands.press_keeping_running("Link", "link_person_catalog_record")?;
        hands.host.opened_library().people().answer_link_wait(true);
        hands.settle()
    })
}
