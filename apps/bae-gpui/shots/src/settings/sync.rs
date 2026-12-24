//! The Sync page in each state of sync, with the S3 key sheet over it.

use std::sync::Arc;

use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::BridgeAccessKeyOutcome;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::{library, sync_page as fixture};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{system, window, Draw};
use crate::shot;

/// Opens the Sync page from the Library pane.
const OPEN: [WindowStep; 2] = [WindowStep::Click("Library"), WindowStep::Click("Sync")];

/// Opens the S3 key sheet and fills both fields.
const TYPE_KEY: [WindowStep; 4] = [
    WindowStep::ClickAndLeave("Replace key…"),
    WindowStep::Type("AKIA4EXAMPLENEW"),
    WindowStep::Key("tab"),
    WindowStep::Type("abcdefghijkl"),
];

/// The page over `host`'s library, after it opens and `steps`.
fn page(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    *host.libraries[0].restore_code.lock().unwrap() = fixture::drawn_restore_code();
    let steps: Vec<_> = OPEN.iter().chain(steps).copied().collect();
    window(renderer, name, board, host, &steps)
}

/// The page on S3 after the key sheet saves a key that core answers with `outcome`.
fn saved_key(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    outcome: BridgeAccessKeyOutcome,
) -> gpui::Result<CapturedShot> {
    let host = fixture::s3();
    host.libraries[0].sync_replies.lock().unwrap().access_key = outcome;
    let steps = [TYPE_KEY.as_slice(), &[WindowStep::ClickAndLeave("Save")]].concat();
    page(renderer, name, board, host, &steps)
}

fn s3(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::s3(), &[])
}

fn dropbox(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::dropbox(), &[])
}

fn onedrive(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::onedrive(), &[])
}

fn code_shown(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::dropbox(), &[WindowStep::ClickAndLeave("Show")])
}

fn pending(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::pending(), &[])
}

fn signed_out_dropbox(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::signed_out_dropbox(), &[])
}

fn signed_out_s3(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::signed_out_s3(), &[])
}

fn signed_out_s3_sign_in(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::ClickAndLeave("Sign in to S3…")];
    page(renderer, name, board, fixture::signed_out_s3(), &steps)
}

fn setup_undone(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = Arc::new(library::not_synced());
    let core = host.clone();
    FakeApp::capture_settings_after(renderer, name, board, host, system(), |scene| {
        OPEN.iter().try_for_each(|step| scene.step(*step))?;
        core.opened_settings().sync().set_status(fixture::undone_setup());
        scene.settle()
    })
}

fn key_empty(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let steps = [WindowStep::ClickAndLeave("Replace key…")];
    page(renderer, name, board, fixture::s3(), &steps)
}

fn key_filled(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, fixture::s3(), &TYPE_KEY)
}

fn key_checking(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = fixture::s3();
    host.line.hold("use_access_key");
    let steps = [TYPE_KEY.as_slice(), &[WindowStep::ClickAndLeave("Save")]].concat();
    page(renderer, name, board, host, &steps)
}

pub(super) const SCENES: [Scene<Draw>; 14] = [
    shot("gpui.settings.sync.s3", s3),
    shot("gpui.settings.sync.dropbox", dropbox),
    shot("gpui.settings.sync.onedrive", onedrive),
    shot("gpui.settings.sync.code-shown", code_shown),
    shot("gpui.settings.sync.pending", pending),
    shot("gpui.settings.sync.signed-out-dropbox", signed_out_dropbox),
    shot("gpui.settings.sync.signed-out-s3", signed_out_s3),
    shot("gpui.settings.sync.signed-out-s3-sign-in", signed_out_s3_sign_in),
    shot("gpui.settings.sync.setup-undone", setup_undone),
    shot("gpui.settings.sync.s3-replace-key-empty", key_empty),
    shot("gpui.settings.sync.s3-replace-key-filled", key_filled),
    shot("gpui.settings.sync.s3-replace-key-checking", key_checking),
    shot("gpui.settings.sync.s3-replace-key-refused", |renderer, name, board| {
        saved_key(renderer, name, board, BridgeAccessKeyOutcome::Refused)
    }),
    shot("gpui.settings.sync.s3-key-replaced", |renderer, name, board| {
        let replaced = Some("a1b2c3d4e5f6".to_owned());
        saved_key(renderer, name, board, BridgeAccessKeyOutcome::Saved { replaced })
    }),
];
