use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{div, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window};

/// A ruled heading over a part of a form.
#[derive(IntoElement)]
pub struct GpuiFormHeading {
    pub title: SharedString,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiFormHeading {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .w_full()
            .pb(ThemeSpace::INLINE)
            .border_b_1()
            .border_color(self.theme.color(GpuiThemeColor::HAIRLINE))
            .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(div().child(shown_text(self.title, cx)))
    }
}
