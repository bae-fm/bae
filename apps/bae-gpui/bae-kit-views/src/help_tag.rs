//! The words a control shows under a resting pointer.

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
};
use gpui::{
    point, px, App, BoxShadow, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

use crate::shot_elements::shot_text;

#[derive(IntoElement)]
pub struct GpuiHelpTag {
    pub text: SharedString,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiHelpTag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        GpuiThemeTextStyle::CELL
            .styled_div(true)
            .rounded(ThemeRadius::CHIP)
            .bg(self.theme.surfaces().elevated)
            .border_1()
            .border_color(self.theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            .shadow(vec![BoxShadow {
                color: self.theme.color(GpuiThemeColor::SHADOW).into(),
                offset: point(px(0.), px(4.)),
                blur_radius: px(12.),
                spread_radius: px(0.),
                inset: false,
            }])
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .whitespace_nowrap()
            // The border takes a point of the tag's padding.
            .px(ThemeSpace::COMPACT - ThemeSpace::HAIRLINE)
            .py(ThemeSpace::LINE - ThemeSpace::HAIRLINE)
            .child(shot_text(self.text, cx))
    }
}
