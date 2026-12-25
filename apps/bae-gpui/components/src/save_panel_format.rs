//! The format choice of the Save as sheet.

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{
    div, px, AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled,
    Window,
};

/// The width of the pop-up beside the label.
pub const FORMAT_POP_UP_WIDTH: Pixels = px(190.);

/// The "Format:" label beside the pop-up of the formats.
#[derive(IntoElement)]
pub struct GpuiSavePanelFormat {
    pub label: SharedString,
    pub pop_up: AnyElement,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiSavePanelFormat {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div().w_full().flex().justify_center().child(
            self.direction
                .row(div())
                .h(px(34.))
                .items_center()
                .gap(ThemeSpace::SECTION)
                .child(
                    GpuiThemeTextStyle::BODY
                        .styled_div(true)
                        .flex_none()
                        .whitespace_nowrap()
                        .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
                        .child(shown_text(self.label, cx)),
                )
                .child(self.pop_up),
        )
    }
}
