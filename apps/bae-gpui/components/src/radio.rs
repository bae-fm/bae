use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use gpui::{div, prelude::FluentBuilder, px, Div, ParentElement, Styled};

pub struct GpuiRadio;

impl GpuiRadio {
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
