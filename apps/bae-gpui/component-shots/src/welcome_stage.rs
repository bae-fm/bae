//! What the welcome components' shots stand in.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, BridgeLibrary};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_shots_harness::BaeShotLook;
use bae_gpui_welcome_screen::WelcomeChoose;
use gpui::{div, App, AppContext, Div, Entity, IntoElement, ParentElement, Styled, Tiling, Window};

use crate::gpui_presentations::stack;

/// The welcome window around `content`, whose title bar shows no name.
pub(super) fn welcome_window(content: impl IntoElement, cx: &App) -> Div {
    let look = BaeShotLook::COMPONENT;
    let body = div().min_h_0().flex_1().flex().items_center().justify_center().child(content);
    GpuiWindow::new(cx).frame(
        WindowFrame::Client {
            maximized: false,
            tiling: Tiling::default(),
            resizable: true,
            minimizable: true,
        },
        body,
        None,
        look.theme(),
        &look.strings(),
        cx,
    )
}

/// What a welcome component takes from its screen.
pub(super) struct WelcomeParts {
    pub(super) choose: WelcomeChoose,
    pub(super) stack: Entity<Presentations>,
    pub(super) strings: Entity<Strings>,
}

impl WelcomeParts {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let strings =
            window.use_keyed_state("welcome-strings", cx, |_, _| BaeShotLook::COMPONENT.strings());
        Self {
            // A shot presses nothing.
            choose: Rc::new(|_, _, _| unreachable!("a shot chose something on the welcome screen")),
            stack: stack(window, cx),
            strings,
        }
    }
}

/// The libraries the welcome boards list.
pub(super) fn libraries(host: bae_gpui_fake_core::FakeBridgeHost) -> Vec<BridgeLibrary> {
    host.libraries.iter().map(|library| library.library.clone()).collect()
}
