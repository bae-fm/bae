use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace,
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ParentElement, Pixels, Role,
    StatefulInteractiveElement, Styled, Toggled, Window,
};

use crate::{
    control::{symbol, Control, OnReturn},
    shot_elements::{Role as ShotRole, Semantics},
};

/// An on/off choice whose mark and words share a hit target.
pub struct GpuiCheckbox {
    pub control: Control,
    pub checked: bool,
    pub alert: bool,
    pub rtl: bool,
    pub theme: GpuiTheme,
}

impl GpuiCheckbox {
    pub fn disabled_opacity() -> f32 {
        ThemeOpacity::OFF
    }

    /// The width and height of the box that holds the mark, larger in an alert.
    pub fn box_side(alert: bool) -> Pixels {
        if alert {
            px(16.)
        } else {
            px(14.)
        }
    }

    pub fn on_change(
        self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { control, checked, alert, rtl, theme } = self;
        let accent = theme.accent_colors();
        let mark = div()
            .size(Self::box_side(alert))
            .flex_none()
            .rounded(px(3.))
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |mark| {
                mark.bg(accent.fill).text_color(accent.on_fill).child(symbol(
                    "check.svg",
                    GpuiThemeIcon::CHIP.symbol_size(),
                    accent.on_fill,
                ))
            })
            .when(!checked, |mark| {
                mark.bg(theme.surfaces().field)
                    .border_1()
                    .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            });
        let view = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .when(rtl, |view| view.flex_row_reverse())
            .rounded(px(3.))
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .when(!control.enabled, |view| view.opacity(Self::disabled_opacity()))
            .child(mark)
            .child(control.label.clone());
        let view = control.element(view, Role::CheckBox, theme).aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
        let mut semantics = Semantics::new(ShotRole::Toggle, "CheckBox");
        semantics.label = Some(control.label.to_string());
        semantics.enabled = control.enabled;
        semantics.value = Some(if checked { "on" } else { "off" }.into());
        control
            .action(view, OnReturn::PassOn, move |window, cx| change(&!checked, window, cx))
            .observed(semantics, cx)
    }
}
