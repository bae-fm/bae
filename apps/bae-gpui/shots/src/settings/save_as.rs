//! The Settings window on its Save as pane.

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::save_as as fixture;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{window, Draw};
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 10] = [
    shot("gpui.settings.save-as", pane),
    shot("gpui.settings.save-as.format-menu", format_menu),
    shot("gpui.settings.save-as.delete-format", delete_format),
    shot("gpui.settings.save-as.last-format", last_format),
    shot("gpui.settings.save-as.name-invalid", name_invalid),
    shot("gpui.settings.save-as.format-editor", format_editor),
    shot("gpui.settings.save-as.format-picker", format_picker),
    shot("gpui.settings.save-as.bit-depth-menu", bit_depth_menu),
    shot("gpui.settings.save-as.bitrate-menu", bitrate_menu),
    shot("gpui.settings.save-as.format-name-taken", format_name_taken),
];

/// Chooses the Save as pane in the list.
const SAVE_AS: WindowStep = WindowStep::Click("Save as");

fn after(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    let steps = [&[SAVE_AS], steps].concat();
    window(renderer, name, board, host, &steps)
}

fn pane(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    after(renderer, name, board, fixture::formats(), &[])
}

fn format_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    after(renderer, name, board, fixture::formats(), &[WindowStep::Click("More")])
}

fn delete_format(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    // MP3's menu.
    let steps = [WindowStep::ClickNth("More", 1), WindowStep::Press("Delete…")];
    after(renderer, name, board, fixture::formats(), &steps)
}

fn last_format(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    after(renderer, name, board, fixture::last_format(), &[WindowStep::Click("More")])
}

fn name_invalid(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    after(renderer, name, board, fixture::invalid_name(), &[])
}

fn format_editor(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    after(renderer, name, board, fixture::formats(), &[WindowStep::Click("MP3")])
}

fn format_picker(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("MP3"), WindowStep::Click("Format")];
    after(renderer, name, board, fixture::formats(), &steps)
}

fn bit_depth_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("FLAC"), WindowStep::Click("Bit depth")];
    after(renderer, name, board, fixture::formats(), &steps)
}

fn bitrate_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("MP3"), WindowStep::Click("Bitrate")];
    after(renderer, name, board, fixture::formats(), &steps)
}

fn format_name_taken(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [
        WindowStep::Click("Phone"),
        WindowStep::Click("Name"),
        WindowStep::Key("ctrl-a"),
        WindowStep::Type("MP3"),
        WindowStep::Key("enter"),
        // A second click closes the menu, so that the focus has left the name field.
        WindowStep::Click("Format"),
        WindowStep::Click("Format"),
    ];
    after(renderer, name, board, fixture::formats(), &steps)
}
