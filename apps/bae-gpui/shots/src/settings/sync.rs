//! The Sync page in each state of sync, with the S3 key sheet over it.

use std::sync::Arc;

use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{
    BridgeAccessKeyOutcome, BridgeDiscovery, BridgeFirewallBlock, BridgeKeptHere, BridgeNotServing,
    BridgeServing,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::{kept_library as kept, library, sync_page as fixture};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{system, window, Draw};
use crate::shot;

/// Opens the Sync page from the Library pane.
const OPEN: [WindowStep; 3] =
    [WindowStep::Click("Library"), WindowStep::Click("Sync"), WindowStep::Leave];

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

/// The page on the computer that keeps the library, as `kept` says, after `steps`.
fn kept_here(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    kept: BridgeKeptHere,
    steps: &[WindowStep],
) -> gpui::Result<CapturedShot> {
    page(renderer, name, board, kept::kept_here(kept), steps)
}

fn every_address(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let addresses = vec![kept::wifi(), kept::tailscale()];
    let serving = BridgeServing::Running { addresses, firewall: None };
    kept_here(renderer, name, board, BridgeKeptHere { serving, ..kept::served() }, &[])
}

fn bad_address(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let steps = [
        WindowStep::ClickAndLeave("External address"),
        WindowStep::Type("my house"),
        WindowStep::Key("enter"),
        // A click on a button takes the keys from the field.
        WindowStep::Click("Show"),
        WindowStep::ClickAndLeave("Hide"),
    ];
    kept_here(renderer, name, board, BridgeKeptHere { external: None, ..kept::served() }, &steps)
}

fn listen_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let reason = BridgeNotServing::Failed { detail: "Too many open files (os error 24)".into() };
    kept_here(renderer, name, board, kept::not_serving(reason), &[])
}

fn not_announced(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let discovery = BridgeDiscovery::Failed { detail: "the service could not register".into() };
    kept_here(renderer, name, board, BridgeKeptHere { discovery, ..kept::served() }, &[])
}

pub(super) const SCENES: [Scene<Draw>; 25] = [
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
    shot("gpui.settings.sync.kept-here", every_address),
    shot("gpui.settings.sync.kept-here-no-address", |renderer, name, board| {
        let kept = BridgeKeptHere { external: None, ..kept::served() };
        kept_here(renderer, name, board, kept, &[])
    }),
    shot("gpui.settings.sync.kept-here-bad-address", bad_address),
    shot("gpui.settings.sync.kept-here-port-taken", |renderer, name, board| {
        kept_here(renderer, name, board, kept::not_serving(BridgeNotServing::PortTaken), &[])
    }),
    shot("gpui.settings.sync.kept-here-network-gone", |renderer, name, board| {
        let open = [WindowStep::ClickAndLeave("Available on")];
        kept_here(renderer, name, board, kept::wifi_gone(), &open)
    }),
    shot("gpui.settings.sync.kept-here-failed", listen_failed),
    shot("gpui.settings.sync.kept-here-not-announced", not_announced),
    shot("gpui.settings.sync.kept-here-firewall", |renderer, name, board| {
        let kept = kept::blocked(BridgeFirewallBlock::EveryNetwork);
        kept_here(renderer, name, board, kept, &[])
    }),
    shot("gpui.settings.sync.kept-here-firewall-wifi", |renderer, name, board| {
        kept_here(renderer, name, board, kept::blocked(kept::wifi_blocked()), &[])
    }),
    shot("gpui.settings.sync.kept-on", |renderer, name, board| {
        page(renderer, name, board, kept::kept_on(), &[])
    }),
    shot("gpui.settings.sync.kept-on-no-answer", |renderer, name, board| {
        page(renderer, name, board, kept::kept_on_no_answer(), &[])
    }),
];
