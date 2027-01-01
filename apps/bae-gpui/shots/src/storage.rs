//! The Storage Manager window's scenes.

use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::storage::StorageBoard;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};
use bae_gpui_storage_cells::{StorageTableColumn, StorageTableLayout};

use super::Draw;
use crate::shot;

pub(super) const SCENES: [Scene<Draw>; 33] = [
    shot("gpui.storage.move-to-cloud", move_to_cloud),
    shot("gpui.storage.release-menu", release_menu),
    shot("gpui.storage.release-menu.kept-here", |renderer, name, board| {
        shown(renderer, name, board, StorageBoard::kept_here(), &FIRST_RELEASE_MENU)
    }),
    shot("gpui.storage.release-menu.kept-on", |renderer, name, board| {
        shown(renderer, name, board, StorageBoard::kept_on(), &FIRST_RELEASE_MENU)
    }),
    shot("gpui.storage.release-menu.move-failed", release_menu_move_failed),
    shot("gpui.storage.unpin-several", unpin_several),
    shot("gpui.storage.window", window),
    shot("gpui.storage.window.cloud-only", cloud_only),
    shot("gpui.storage.window.columns-narrow", columns_narrow),
    shot("gpui.storage.window.columns-narrowed", columns_narrowed),
    shot("gpui.storage.window.compact", compact),
    shot("gpui.storage.window.every-row-state", every_row_state),
    shot("gpui.storage.window.file-failed", file_failed),
    shot("gpui.storage.window.file-selected", file_selected),
    shot("gpui.storage.window.filter-no-match", filter_no_match),
    shot("gpui.storage.window.inspector-empty", inspector_empty),
    shot("gpui.storage.window.inspector-failed", inspector_failed),
    shot("gpui.storage.window.kept-here", |renderer, name, board| {
        shown(renderer, name, board, StorageBoard::kept_here(), &[])
    }),
    shot("gpui.storage.window.kept-on", |renderer, name, board| {
        shown(renderer, name, board, StorageBoard::kept_on(), &[])
    }),
    shot("gpui.storage.window.loading", loading),
    shot("gpui.storage.window.move-failed", move_failed),
    shot("gpui.storage.window.move-to-this-device-failed", move_to_this_device_failed),
    shot("gpui.storage.window.move-to-this-device-queued", move_to_this_device_queued),
    shot("gpui.storage.window.moving-to-mac", moving_to_this_device),
    shot("gpui.storage.window.no-library", no_library),
    shot("gpui.storage.window.original-missing", |renderer, name, board| {
        shown(renderer, name, board, StorageBoard::original_missing(), &[GLASS_HARBOR])
    }),
    shot("gpui.storage.window.pin-failed", pin_failed),
    shot("gpui.storage.window.pin-queued", pin_queued),
    shot("gpui.storage.window.pinning", pinning),
    shot("gpui.storage.window.release-selected", release_selected),
    shot("gpui.storage.window.upload-queued", upload_queued),
    shot("gpui.storage.window.upload-waiting", upload_waiting),
    shot("gpui.storage.window.uploading-inspector", uploading_inspector),
];

/// Opens the inspector on Field Recordings and selects its last file.
const RIP_LOG: [WindowStep; 3] = [
    WindowStep::DoublePress("Field Recordings"),
    WindowStep::ScrollToEnd("01 Harbor Lights.flac"),
    WindowStep::Press("Field Recordings.log"),
];

/// Opens the inspector on Glass Harbor.
const GLASS_HARBOR: WindowStep = WindowStep::DoublePress("Glass Harbor");

/// Opens the inspector on the first release, and its menu.
const FIRST_RELEASE_MENU: [WindowStep; 2] =
    [WindowStep::DoublePress("Blue Room Sessions"), WindowStep::MenuPressAt(300., 90.)];

/// The columns of a table the person narrowed: the artist, the media and the date added
/// hidden.
fn narrowed_columns() -> StorageTableLayout {
    StorageTableLayout::standard()
        .setting(StorageTableColumn::Artist, true)
        .setting(StorageTableColumn::Media, true)
        .setting(StorageTableColumn::DateAdded, true)
        .resizing(StorageTableColumn::Storage, 240.)
        .resizing(StorageTableColumn::Files, 44.)
        .resizing(StorageTableColumn::Size, 76.)
}

fn shown(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    releases: StorageBoard,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    let columns = StorageTableLayout::standard();
    FakeApp::capture_storage(renderer, name, board, releases.host(), &columns, steps)
}

fn move_to_cloud(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::MenuPress("Copper Sky"), WindowStep::Press("Move to cloud")];
    shown(renderer, name, board, StorageBoard::releases(), &steps)
}

fn release_menu(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [
        WindowStep::DoublePress("Blue Room Sessions"),
        WindowStep::MenuPressAt(300., 90.),
        WindowStep::Key("down"),
        WindowStep::Key("down"),
        WindowStep::Key("down"),
    ];
    shown(renderer, name, board, StorageBoard::at_rest("Blue Room Sessions"), &steps)
}

fn release_menu_move_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [
        WindowStep::DoublePress("Northbound"),
        WindowStep::MenuPressAt(190., 314.),
        WindowStep::Key("down"),
        WindowStep::Key("down"),
    ];
    shown(renderer, name, board, StorageBoard::move_failed("Northbound"), &steps)
}

fn unpin_several(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [
        WindowStep::Press("Driftwood"),
        WindowStep::CtrlPress("Long Weekend"),
        WindowStep::CtrlPress("Winter Kitchen"),
        WindowStep::Click("Inspector"),
        WindowStep::MenuPress("Driftwood"),
        WindowStep::Press("Unpin"),
    ];
    shown(renderer, name, board, StorageBoard::unpin_several(), &steps)
}

fn window(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::releases(), &[])
}

fn cloud_only(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("Cloud")];
    shown(renderer, name, board, StorageBoard::cloud_only(), &steps)
}

fn columns_narrow(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = StorageBoard::at_rest("Copper Sky").host();
    let steps = [WindowStep::DoublePress("Copper Sky")];
    FakeApp::capture_storage(renderer, name, board, host, &narrowed_columns(), &steps)
}

fn columns_narrowed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = StorageBoard::releases().host();
    FakeApp::capture_storage(renderer, name, board, host, &narrowed_columns(), &[])
}

fn compact(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Press("Copper Sky")];
    shown(renderer, name, board, StorageBoard::releases(), &steps)
}

fn every_row_state(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::every_row_state(), &[])
}

fn file_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::file_unread(), &RIP_LOG)
}

fn file_selected(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::uploading(), &RIP_LOG)
}

fn inspector_empty(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("Inspector")];
    shown(renderer, name, board, StorageBoard::releases(), &steps)
}

fn inspector_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::DoublePress("Field Recordings")];
    shown(renderer, name, board, StorageBoard::inspector_unread(), &steps)
}

fn filter_no_match(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::Click("Filter"), WindowStep::Type("zzz"), WindowStep::Key("escape")];
    shown(renderer, name, board, StorageBoard::no_releases(), &steps)
}

fn loading(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::loading(), &[])
}

fn move_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let releases = StorageBoard::move_failed("Glass Harbor");
    shown(renderer, name, board, releases, &[GLASS_HARBOR])
}

fn move_to_this_device_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let releases = StorageBoard::move_to_this_device_failed();
    shown(renderer, name, board, releases, &[GLASS_HARBOR])
}

fn move_to_this_device_queued(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let releases = StorageBoard::move_to_this_device_queued();
    shown(renderer, name, board, releases, &[GLASS_HARBOR])
}

fn moving_to_this_device(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let releases = StorageBoard::moving_to_this_device();
    shown(renderer, name, board, releases, &[GLASS_HARBOR])
}

fn no_library(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::empty_device();
    FakeApp::capture_storage(renderer, name, board, host, &StorageTableLayout::standard(), &[])
}

fn pin_failed(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::pin_failed(), &[GLASS_HARBOR])
}

fn pin_queued(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::pin_queued(), &[GLASS_HARBOR])
}

fn pinning(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::DoublePress("Late Arrivals")];
    shown(renderer, name, board, StorageBoard::pinning(), &steps)
}

fn release_selected(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::DoublePress("Copper Sky")];
    shown(renderer, name, board, StorageBoard::at_rest("Copper Sky"), &steps)
}

fn upload_queued(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::upload_queued(), &[GLASS_HARBOR])
}

fn upload_waiting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    shown(renderer, name, board, StorageBoard::upload_waiting(), &[GLASS_HARBOR])
}

fn uploading_inspector(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::DoublePress("Field Recordings")];
    shown(renderer, name, board, StorageBoard::uploading(), &steps)
}
