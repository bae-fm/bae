//! What the welcome components' shots stand in.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, BridgeLibrary};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_shots_harness::BaeShotLook;
use bae_gpui_welcome_screen::WelcomeChoose;
use gpui::{div, App, AppContext, Div, Entity, IntoElement, ParentElement, Styled, Tiling, Window};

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

/// What a welcome component chooses with: a shot presses nothing.
pub(super) fn choose() -> WelcomeChoose {
    Rc::new(|_, _, _| unreachable!("a shot chose something on the welcome screen"))
}

/// The words a welcome component reads.
pub(super) fn strings(window: &mut Window, cx: &mut App) -> Entity<Strings> {
    window.use_keyed_state("welcome-strings", cx, |_, _| BaeShotLook::COMPONENT.strings())
}

/// The libraries the welcome boards list.
pub(super) fn libraries(host: bae_gpui_fake_core::FakeBridgeHost) -> Vec<BridgeLibrary> {
    host.libraries.iter().map(|library| library.library.clone()).collect()
}
