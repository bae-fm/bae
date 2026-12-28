//! The sheet that merges a person with another, over their page: the field that finds the other
//! person, then the question with the preview.

use std::time::Duration;

use bae_gpui_app_host::SceneHands;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::library::person_merge as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{choose_view, window};
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 2] =
    [shot("gpui.library.person.merge", found), shot("gpui.library.person.merge-confirm", confirm)];

/// The pause after which the field reads what its text finds.
const TYPING_PAUSE: Duration = Duration::from_millis(200);

/// The merge sheet of Mara Quill's page in the Artists view with *Mara* typed and Mara Quil
/// picked from what it finds, after `act`.
fn merge_sheet(
    r: &ShotRenderer,
    name: &str,
    board: BoardSize,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(fixture::library());
    window(r, name, board, host, |hands| {
        choose_view(hands, "Artists")?;
        hands.press("Mara Quill")?;
        hands.press("More")?;
        hands.press("Merge…")?;
        hands.type_and_pause("Mara", TYPING_PAUSE)?;
        hands.settle()?;
        hands.press("Mara Quil, Guitar, Producer")?;
        act(hands)
    })
}

fn found(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    merge_sheet(r, name, board, |_| Ok(()))
}

fn confirm(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    merge_sheet(r, name, board, |hands| hands.press("Merge…"))
}
