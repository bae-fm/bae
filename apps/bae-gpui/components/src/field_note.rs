use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiErrorLine};
use gpui::{App, ElementId, IntoElement, ParentElement, SharedString, Styled};

pub enum FieldNote {
    Note(SharedString),
    Error(SharedString),
}

impl FieldNote {
    pub fn element(self, id: impl Into<ElementId>, theme: GpuiTheme, cx: &App) -> impl IntoElement {
        match self {
            Self::Error(error) => GpuiErrorLine::element(id, error, theme, cx).into_any_element(),
            Self::Note(note) => GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .min_w_0()
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(note, cx))
                .into_any_element(),
        }
    }
}
