//! The play and pause button.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{
    div, px, AnyElement, App, FocusHandle, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::control::{help_tip, symbol, Control};

/// The glyph alone, in a round footprint `side` wide. While core loads a track the control shows
/// pause, and a press lands the load paused.
pub struct PlayPauseControl<'a> {
    pub focus: &'a FocusHandle,
    pub is_playing: bool,
    pub icon_size: GpuiThemeIcon,
    pub side: Pixels,
    pub theme: GpuiTheme,
}

impl PlayPauseControl<'_> {
    /// `set` takes whether a press asks to play or to pause.
    pub fn element(
        self,
        strings: &Strings,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { focus, is_playing, icon_size, side, theme } = self;
        let (icon, name): (_, SharedString) = if is_playing {
            ("pause.svg", text!(strings, Localizable, "Pause").into())
        } else {
            ("play_arrow.svg", text!(strings, Localizable, "Play").into())
        };
        let control = Control::new("play-pause", name.clone(), focus);
        let view = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .rounded(px(999.))
            .child(symbol(
                icon,
                icon_size.symbol_size(),
                theme.color(GpuiThemeColor::TEXT_PRIMARY),
            ));
        let view = control.element(view, Role::Button, theme).tooltip(help_tip(name, theme));
        control.pressed_button(view, false, move |window, cx| set(!is_playing, window, cx), cx)
    }
}
