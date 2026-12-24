use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{Role as ShotRole, Semantics},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ParentElement, Role,
    StatefulInteractiveElement, Styled, Toggled, Window,
};

pub struct GpuiRadio;

impl GpuiRadio {
    /// A radio row that announces its title and note as one choice.
    pub fn element(
        mut control: Control,
        note: Option<&str>,
        checked: bool,
        direction: TextDirection,
        theme: GpuiTheme,
        choose: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let row = Self::row(&control.label, note, checked, direction, theme)
            .w_full()
            .min_h(px(40.))
            .px(ThemeSpace::GROUP - ThemeSpace::HAIRLINE)
            .py(ThemeSpace::RELATED + ThemeSpace::LINE - ThemeSpace::HAIRLINE);
        if let Some(note) = note {
            control.label = format!("{} {note}", control.label).into();
        }
        let view = control.element(row, Role::RadioButton, theme).aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
        let mut semantics = Semantics::new(ShotRole::Radio, "RadioButton");
        semantics.label = Some(control.label.to_string());
        semantics.selected = Some(checked);
        semantics.enabled = control.enabled;
        control.action(view, OnReturn::PassOn, choose).observed(semantics, cx)
    }

    pub fn row(
        label: &str,
        note: Option<&str>,
        checked: bool,
        direction: TextDirection,
        theme: GpuiTheme,
    ) -> Div {
        direction
            .row(div())
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .items_start()
            .rounded(px(3.))
            .border_1()
            .border_color(gpui::transparent_black())
            .child(Self::mark(checked, theme).mt(ThemeSpace::HAIRLINE))
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    // A long note wraps in the row instead of running past it.
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::INLINE)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(direction.line(label))
                    .when_some(note, |view, note| {
                        view.child(
                            GpuiThemeTextStyle::DETAIL
                                .styled_div(true)
                                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                                .child(direction.line(note)),
                        )
                    }),
            )
    }

    pub(crate) fn mark(checked: bool, theme: GpuiTheme) -> Div {
        let accent = theme.accent_colors();
        div()
            .size(px(14.))
            .flex_none()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |view| {
                view.bg(accent.fill).child(div().size(px(5.)).rounded_full().bg(accent.on_fill))
            })
            .when(!checked, |view| {
                view.border(px(1.5)).border_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
            })
    }
}
