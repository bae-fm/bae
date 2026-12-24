//! The open album in the main window, with what its boards show over it.

use bae_gpui_fixtures::{album as fixture, main_window::ALBUM};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 1] = [shot("gpui.album.delete-album", delete_album)];

/// The open album on `renderer`, after `overlay` opened what the scene shows over it.
fn open_album(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    overlay: &[&str],
) -> gpui::Result<CapturedShot> {
    let stage = MainWindowStage { host: fixture::library(), open_album: Some(ALBUM) };
    stage.capture(renderer, name, board, |hands| {
        overlay.iter().try_for_each(|label| hands.press(label))
    })
}

fn delete_album(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_album(renderer, name, board, &["Album options", "Delete album…"])
}
