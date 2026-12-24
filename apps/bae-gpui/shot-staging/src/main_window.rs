//! The main window over a fake library, as a screen scene states it.

use bae_gpui_app_host::{FakeApp, SceneHands};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::main_window::publish_position;
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, ShotRenderer};

/// What a scene of the main window states.
pub struct MainWindowStage<'a> {
    /// The library of [`bae_gpui_fixtures::main_window::library`], with what the scene's
    /// surfaces read.
    pub host: FakeBridgeHost,
    /// The title of the album whose page is open, `None` for the grid alone.
    pub open_album: Option<&'a str>,
    /// Whether the window is the one the person works in.
    pub active: bool,
}

impl MainWindowStage<'_> {
    /// Draws the window with its library's track at 1:42, after `overlay` opened what
    /// the scene shows over it, as a person does.
    pub fn capture(
        self,
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        overlay: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        let Self { host, open_album, active } = self;
        FakeApp::capture_after(
            renderer,
            name,
            board,
            host,
            None,
            || Ok(BaeShotLook::SCREEN.locale()),
            |hands| {
                if active {
                    hands.activate_window()?;
                }
                publish_position(hands.host);
                hands.settle()?;
                if let Some(title) = open_album {
                    hands.press(title)?;
                }
                overlay(hands)
            },
        )
    }
}
