use std::{error::Error, fmt, io};

use bae_gpui::{
    instance::{Edition, LaunchError},
    launch_notice_for_shot, ShotLaunchFailure,
};
use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{strings::LocaleReadError, BridgeOpenStep};
use bae_gpui_fake_core::{FakeBridgeHost, OwedAnswers};
use bae_gpui_fixtures::welcome_opening as fixture;
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};
use bae_gpui_test_support::Settling;

pub(super) type Draw = fn(&ShotRenderer, &str, BoardSize) -> gpui::Result<CapturedShot>;

pub(super) const SCENES: [Scene<Draw>; 14] = [
    shot("gpui.welcome.opening.finding-libraries", finding),
    shot("gpui.welcome.opening.steps", counted),
    shot("gpui.welcome.opening.uncounted", uncounted),
    shot("gpui.welcome.opening.library-locked", locked),
    shot("gpui.welcome.opening.start-failed", start_failed),
    shot("gpui.welcome.opening.start-failed-details", start_failed_details),
    shot("gpui.welcome.opening.edition-conflict", edition_conflict),
    shot("gpui.welcome.opening.handoff-failed", handoff_failed),
    shot("gpui.welcome.opening.delivery-uncertain", delivery_uncertain),
    shot("gpui.welcome.opening.setup-failed", setup_failed),
    shot("gpui.welcome.opening.listener-failed", listener_failed),
    shot("gpui.welcome.opening.launch-details", launch_details),
    shot("gpui.welcome.opening.update-failed", update_failed),
    shot("gpui.welcome.opening.update-failed-details", update_failed_details),
];

const fn shot(name: &'static str, draw: Draw) -> Scene<Draw> {
    Scene { name, draw }
}

fn player(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    held: Option<&str>,
) -> gpui::Result<CapturedShot> {
    FakeApp::capture(renderer, name, board, host, held, || Ok(BaeShotLook::SCREEN.locale()), false)
}

fn finding(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    player(renderer, name, board, FakeBridgeHost::empty_device(), Some("list_libraries"))
}

fn counted(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    player(
        renderer,
        name,
        board,
        fixture::opening_progress(BridgeOpenStep::Rebuilding, 45, 100),
        Some("open_library"),
    )
}

fn uncounted(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    player(
        renderer,
        name,
        board,
        fixture::opening_progress(BridgeOpenStep::Migrating, 0, 0),
        Some("open_library"),
    )
}

fn locked(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    player(renderer, name, board, fixture::locked_library(), None)
}

fn start_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    startup_notice(renderer, name, board, false)
}

fn start_failed_details(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    startup_notice(renderer, name, board, true)
}

fn startup_notice(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    details: bool,
) -> gpui::Result<CapturedShot> {
    FakeApp::capture(
        renderer,
        name,
        board,
        FakeBridgeHost::empty_device(),
        None,
        || {
            Err(LocaleReadError::new(
                "GetUserPreferredUILanguages",
                io::Error::other("The device could not read its language settings"),
            ))
        },
        details,
    )
}

fn edition_conflict(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    launch(
        renderer,
        name,
        board,
        ShotLaunchFailure::Launch(&LaunchError::OtherEdition(Edition::Baeium)),
        false,
    )
}

fn handoff_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    launch(
        renderer,
        name,
        board,
        ShotLaunchFailure::Launch(&LaunchError::Handoff(io::Error::other(
            "Local launch exchange timed out",
        ))),
        false,
    )
}

fn delivery_uncertain(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    launch(
        renderer,
        name,
        board,
        ShotLaunchFailure::Launch(&LaunchError::Uncertain(io::Error::other(
            "Local launch exchange timed out",
        ))),
        false,
    )
}

fn setup_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    launch(
        renderer,
        name,
        board,
        ShotLaunchFailure::Launch(&LaunchError::Setup(io::Error::other(
            "The device could not open the player directory",
        ))),
        false,
    )
}

fn listener_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let error = io::Error::other("The launch listener stopped");
    launch(renderer, name, board, ShotLaunchFailure::ListenerStopped(&error), false)
}

fn launch_details(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let timeout = io::Error::new(io::ErrorKind::TimedOut, "Local launch exchange timed out");
    let failure = LaunchError::Handoff(io::Error::new(timeout.kind(), PlayerDidNotReply(timeout)));
    launch(renderer, name, board, ShotLaunchFailure::Launch(&failure), true)
}

const FAILED_UPDATE: ShotLaunchFailure<'static> =
    ShotLaunchFailure::FailedUpdate { version: "0.12.0" };

fn update_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    launch(renderer, name, board, FAILED_UPDATE, false)
}

fn update_failed_details(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    launch(renderer, name, board, FAILED_UPDATE, true)
}

#[derive(Debug)]
struct PlayerDidNotReply(io::Error);

impl fmt::Display for PlayerDidNotReply {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The player did not reply")
    }
}

impl Error for PlayerDidNotReply {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

fn launch(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    failure: ShotLaunchFailure<'_>,
    details: bool,
) -> gpui::Result<CapturedShot> {
    let look = BaeShotLook::SCREEN;
    let mut cx = renderer.context();
    let settling = cx.update(|cx| Settling::install(cx, OwedAnswers::default()));
    let window = cx
        .open_window(board.viewport(), |window, cx| {
            launch_notice_for_shot(
                failure,
                look.preferences(),
                &look.strings(),
                details,
                window,
                cx,
            )
        })?
        .into();
    cx.simulate_window_scale_factor_change(window, look.scale);
    settling.wait_for_shot(&mut cx, None, |_| 0).map_err(io::Error::other)?;
    ShotRenderer::capture_settled(&mut cx, window, name, board, look)
}
