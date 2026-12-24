//! *Save as* from the playing track's menu, and Settings on its Save as page over that sheet.

use bae_gpui_app_host::SceneHands;
use bae_gpui_fixtures::{album as fixture, main_window::ALBUM};
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use gpui::{point, px, size, Bounds};

use crate::{shot, Draw};

pub(crate) const SCENES: [Scene<Draw>; 6] = [
    shot("gpui.album.save-as", sheet),
    shot("gpui.album.save-as.edit-formats", edit_formats),
    shot("gpui.album.save-as.edit-formats-added", edit_formats_added),
    shot("gpui.album.save-as.edit-formats-adding", edit_formats_adding),
    shot("gpui.album.save-as.format-menu", format_menu),
    shot("gpui.album.save-as.new-format-chosen", new_format_chosen),
];

/// The open album with the *Save as* sheet of its playing track, after `act` did what the
/// scene shows from there.
fn open_sheet(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    active: bool,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let stage =
        MainWindowStage { host: fixture::saving_a_track(), open_album: Some(ALBUM), active };
    stage.capture(renderer, name, board, |hands| {
        // The playing track's row, the fourth of the first column.
        hands.press_secondary_at(point(px(520.), px(812.)))?;
        hands.press("Save as…")?;
        act(hands)
    })
}

/// Draws Settings on its Save as page where the boards have its window.
fn show_formats(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    let place = Bounds::new(point(px(480.), px(24.)), size(px(690.), px(960.)));
    hands.show_settings_over(SettingsPage::SaveAs, place)
}

fn sheet(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_sheet(renderer, name, board, true, |_| Ok(()))
}

fn format_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_sheet(renderer, name, board, true, |hands| hands.press("Format"))
}

fn new_format_chosen(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_sheet(renderer, name, board, true, |hands| {
        show_formats(hands)?;
        hands.press("Add format…")?;
        hands.press("Done")?;
        hands.close_settings_over()?;
        hands.press("Format")
    })
}

fn edit_formats(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_sheet(renderer, name, board, false, show_formats)
}

fn edit_formats_adding(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_sheet(renderer, name, board, false, |hands| {
        show_formats(hands)?;
        hands.press("Add format…")
    })
}

fn edit_formats_added(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_sheet(renderer, name, board, false, |hands| {
        show_formats(hands)?;
        hands.press("Add format…")?;
        hands.press("Done")
    })
}
