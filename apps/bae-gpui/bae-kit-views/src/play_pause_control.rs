//! The play/pause toggle that the now-playing bar and the queue share.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeRadius},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, FocusHandle, ParentElement, Pixels, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::control::{help_tip, symbol, Control};

/// How the control is drawn.
#[derive(Clone, Copy)]
pub enum PlayPauseLook {
    /// The glyph alone, in a round footprint `side` wide.
    Bare { side: Pixels },
    /// The queue's now-playing card: the glyph in secondary text on a rounded hover fill.
    Card,
}

/// While core loads a track the control shows pause, and a press lands the load paused.
pub struct PlayPauseControl<'a> {
    pub focus: &'a FocusHandle,
    pub is_playing: bool,
    pub icon_size: GpuiThemeIcon,
    pub look: PlayPauseLook,
    pub theme: GpuiTheme,
}

impl PlayPauseControl<'_> {
    pub fn element(
        self,
        strings: &Strings,
        toggle: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { focus, is_playing, icon_size, look, theme } = self;
        let (icon, name): (_, SharedString) = if is_playing {
            ("pause.svg", text!(strings, Localizable, "Pause").into())
        } else {
            ("play_arrow.svg", text!(strings, Localizable, "Play").into())
        };
        let color = match look {
            PlayPauseLook::Bare { .. } => GpuiThemeColor::TEXT_PRIMARY,
            PlayPauseLook::Card => GpuiThemeColor::TEXT_SECONDARY,
        };
        let control = Control::new("play-pause", name.clone(), focus);
        let view = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .map(|view| match look {
                PlayPauseLook::Bare { side } => view.size(side).rounded(px(999.)),
                PlayPauseLook::Card => {
                    view.rounded(ThemeRadius::CONTROL).bg(theme.color(GpuiThemeColor::HOVER))
                }
            })
            .child(symbol(icon, icon_size.symbol_size(), theme.color(color)));
        let view = control.element(view, Role::Button, theme).tooltip(help_tip(name, theme));
        control.pressed_button(view, false, toggle, cx)
    }
}
