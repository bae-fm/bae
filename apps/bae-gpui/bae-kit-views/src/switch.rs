use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor},
};
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, ParentElement, Role,
    StatefulInteractiveElement, Styled, Toggled, Window,
};

use crate::{
    control::{over, Control},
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
        let track = if on { theme.accent_colors().fill } else { theme.surfaces().tile };
        let face = theme.color(GpuiThemeColor::ON_FILL);
        let shadow = theme.color(GpuiThemeColor::SHADOW);
        let (track, face, shadow) = if control.enabled {
            (track, face, shadow)
        } else {
            let opacity = 0.45;
            // GPUI fades each paint separately. The knob replaces the track
            // underneath it, so blend it with the surface before painting.
            (
                track.opacity(opacity),
                over(theme.surfaces().elevated, face.opacity(opacity)),
                shadow.opacity(opacity),
            )
        };
        let knob = div().size(px(14.)).rounded_full().bg(face).shadow(vec![BoxShadow {
            color: shadow.into(),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
            inset: false,
        }]);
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
            .bg(track)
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
