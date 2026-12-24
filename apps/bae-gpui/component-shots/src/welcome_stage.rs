//! What the welcome components' shots stand in.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, BridgeLibrary};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_shots_harness::BaeShotLook;
use bae_gpui_welcome_screen::{GpuiWelcomeWindow, WelcomeChoose};
use gpui::{AnyElement, App, Div, Entity, IntoElement, Tiling, Window};

use crate::gpui_menu_bar;

/// The welcome window around `content`, whose title bar shows no name.
pub(super) fn welcome_window(content: impl IntoElement, cx: &App) -> Div {
    framed(Some(gpui_menu_bar::element(None).into_any_element()), content, cx)
}

/// [`welcome_window`] as it shows before the library host has started.
pub(super) fn welcome_window_without_menu_bar(content: impl IntoElement, cx: &App) -> Div {
    framed(None, content, cx)
}

fn framed(menu_bar: Option<AnyElement>, content: impl IntoElement, cx: &App) -> Div {
    let look = BaeShotLook::COMPONENT;
    let frame = WindowFrame::Client {
        maximized: false,
        tiling: Tiling::default(),
        resizable: false,
        minimizable: true,
    };
    GpuiWelcomeWindow { chrome: &GpuiWindow::new(cx), frame, menu_bar, content }.element(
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
