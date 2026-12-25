use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{div, AnyElement, App, IntoElement, ParentElement, SharedString, Styled};

/// The shown picture's name on one line at the lightbox's foot.
pub struct GpuiLightboxCaption;

impl GpuiLightboxCaption {
    pub fn element(label: SharedString, theme: GpuiTheme, cx: &App) -> AnyElement {
        div()
            .w_full()
            .flex()
            .justify_center()
            .px(ThemeSpace::SECTION)
            .py(ThemeSpace::RELATED)
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .min_w_0()
                    .truncate()
                    .text_color(theme.color(GpuiThemeColor::ON_FILL))
                    .child(shown_text(label, cx)),
            )
            .into_any_element()
    }
}
