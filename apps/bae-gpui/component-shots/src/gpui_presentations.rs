//! The empty stack a button's capture opens its menu on.

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_shots_harness::BaeShotLook;
use gpui::{App, AppContext, Entity, Window};

pub(super) fn stack(window: &mut Window, cx: &mut App) -> Entity<Presentations> {
    window
        .use_keyed_state("shot-stack-holder", cx, |window, cx| {
            let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
            let strings = cx.new(|_| BaeShotLook::strings());
            let root = cx.focus_handle();
            cx.new(|cx| Presentations::new(root, theme, strings, true, window, cx))
        })
        .read(cx)
        .clone()
}

/// The strings a capture's component reads.
pub(super) fn strings(window: &mut Window, cx: &mut App) -> Entity<Strings> {
    window
        .use_keyed_state("shot-strings-holder", cx, |_, cx| cx.new(|_| BaeShotLook::strings()))
        .read(cx)
        .clone()
}
