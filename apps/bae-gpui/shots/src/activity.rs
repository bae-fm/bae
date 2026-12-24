//! The title bar's Activity panel over the grid, as its boards show it.

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::BridgeActivityLine;
use bae_gpui_fake_core::{FakeBridgeHost, FakeSync};
use bae_gpui_fixtures::activity as fixture;
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 7] = [
    shot("gpui.activity.panel.moving", moving),
    shot("gpui.activity.panel.needs-attention", needs_attention),
    shot("gpui.activity.panel.paused", paused),
    shot("gpui.activity.panel.problem-open", problem_open),
    shot("gpui.activity.panel.problems", problems),
    shot("gpui.activity.panel.status-failed", status_failed),
    shot("gpui.activity.panel.subsonic-not-running", subsonic_not_running),
];

/// The grid on `host`'s computer, after `act` did what core and the person do there.
fn grid(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    MainWindowStage { host, open_album: None, active: true }.capture(renderer, name, board, act)
}

/// The panel open over the grid once core said `says`, its lines as far as `lines` states.
fn panel(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    says: fn(&FakeSync),
    lines: &[(BridgeActivityLine, f64)],
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::host(), |hands| {
        open_panel(hands, says)?;
        fixture::progress(&hands.host.opened_settings().sync(), lines);
        hands.settle()
    })
}

/// Has core say `says`, and opens the panel from the title bar.
fn open_panel(hands: &mut SceneHands<'_>, says: fn(&FakeSync)) -> gpui::Result<()> {
    says(&hands.host.opened_settings().sync());
    hands.settle()?;
    hands.press("Activity")
}

fn moving(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let lines = [
        (BridgeActivityLine::Uploads, 0.43),
        (BridgeActivityLine::Pins, 0.3),
        (BridgeActivityLine::MovingToThisDevice, 0.2),
    ];
    panel(renderer, name, board, fixture::moving, &lines)
}

fn needs_attention(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let lines = [(BridgeActivityLine::Uploads, 0.)];
    panel(renderer, name, board, fixture::signed_out, &lines)
}

fn paused(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let lines = [(BridgeActivityLine::Uploads, 0.3), (BridgeActivityLine::Pins, 0.)];
    panel(renderer, name, board, fixture::paused, &lines)
}

fn status_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    panel(renderer, name, board, fixture::unreadable, &[])
}

fn problems(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::with_problems(), |hands| {
        hands.switch_library(fixture::BROKEN_LIBRARY)?;
        open_panel(hands, fixture::waiting_uploads)?;
        fixture::progress(
            &hands.host.opened_settings().sync(),
            &[(BridgeActivityLine::Uploads, 0.)],
        );
        hands.settle()
    })
}

fn problem_open(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::without_sign_in(), |hands| {
        hands.press("Activity")?;
        hands.press("Sign-in unavailable")
    })
}

fn subsonic_not_running(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    grid(renderer, name, board, fixture::subsonic_not_running(), |hands| hands.press("Activity"))
}
