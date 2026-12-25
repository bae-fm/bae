use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle};
use gpui::{App, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString, Styled};

use crate::shot_elements::shown_text;

pub struct GpuiErrorLine;

impl GpuiErrorLine {
    pub fn element(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        theme: GpuiTheme,
        cx: &App,
    ) -> impl IntoElement {
        let text = text.into();
        let id = id.into();
        let selector = id.clone();
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .id(id)
            .debug_selector(move || selector.to_string())
            .min_w_0()
            .text_color(theme.color(GpuiThemeColor::DANGER))
            .child(shown_text(text, cx))
    }
}
