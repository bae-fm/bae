use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor},
};
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, ParentElement, Role,
    StatefulInteractiveElement, Styled, Toggled, Window,
};

use crate::{
    control::Control,
    shot_elements::{Role as ShotRole, Semantics},
};

/// An on/off track for a setting named by its row.
pub struct GpuiSwitch {
    pub control: Control,
    pub on: bool,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl GpuiSwitch {
    pub fn on_change(
        self,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { control, on, direction, theme } = self;
        let knob =
            div().size(px(14.)).rounded_full().bg(theme.color(GpuiThemeColor::ON_FILL)).shadow(
                vec![BoxShadow {
                    color: theme.color(GpuiThemeColor::SHADOW).into(),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }],
            );
        let track = direction
            .row(div())
            .w(px(32.))
            .h(px(18.))
            .flex_none()
            .rounded_full()
            .border_1()
            .border_color(gpui::transparent_black())
            .p(px(1.))
            .items_center()
            .when(on, |view| view.justify_end())
            .bg(if on { theme.accent_colors().fill } else { theme.surfaces().tile })
            .when(!control.enabled, |view| view.opacity(0.45))
            .child(knob);
        let track = control.element(track, Role::Switch, theme).aria_toggled(if on {
            Toggled::True
        } else {
            Toggled::False
        });
        let mut semantics = Semantics::new(ShotRole::Toggle, "Switch");
        semantics.label = Some(control.label.to_string());
        semantics.enabled = control.enabled;
        semantics.value = Some(if on { "on" } else { "off" }.into());
        control
            .action(track, false, move |window, cx| change(!on, window, cx))
            .observed(semantics, cx)
    }
}
