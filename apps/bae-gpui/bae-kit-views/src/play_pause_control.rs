//! The play and pause button.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeRadius},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, FocusHandle, ParentElement, Pixels, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::control::{help_tip, symbol, Control, OnReturn};

/// How the play and pause button is drawn: the Mac's `PlayPauseControl.Look`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayPauseLook {
    /// The glyph alone, in a round footprint.
    Bare,
    /// The queue's now-playing card: the glyph in secondary text on a rounded hover fill.
    Card,
}

/// A button `side` wide. While core loads a track it shows pause, and a press lands the load
/// paused.
pub struct PlayPauseControl<'a> {
    pub focus: &'a FocusHandle,
    pub is_playing: bool,
    pub icon_size: GpuiThemeIcon,
    pub side: Pixels,
    pub look: PlayPauseLook,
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
        let Self { focus, is_playing, icon_size, side, look, theme } = self;
        let (icon, name): (_, SharedString) = if is_playing {
            ("pause.svg", text!(strings, Localizable, "Pause").into())
        } else {
            ("play_arrow.svg", text!(strings, Localizable, "Play").into())
        };
        let control = Control::new("play-pause", name.clone(), focus);
        let (radius, fill, glyph) = match look {
            PlayPauseLook::Bare => (px(999.), None, GpuiThemeColor::TEXT_PRIMARY),
            PlayPauseLook::Card => {
                (ThemeRadius::CONTROL, Some(GpuiThemeColor::HOVER), GpuiThemeColor::TEXT_SECONDARY)
            }
        };
        let view = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .rounded(radius)
            .when_some(fill, |view, fill| view.bg(theme.color(fill)))
            .child(symbol(icon, icon_size.symbol_size(), theme.color(glyph)));
        let view = control.element(view, Role::Button, theme).tooltip(help_tip(name, theme));
        control.pressed_button(
            view,
            OnReturn::PassOn,
            move |window, cx| set(!is_playing, window, cx),
            cx,
        )
    }
}
