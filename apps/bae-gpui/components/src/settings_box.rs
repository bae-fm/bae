use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, GpuiDivider, ROW_HEIGHT};
use gpui::{
    div, px, AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, Window,
};

/// Rows share a surface. An empty message, when supplied, takes its own space.
pub struct GpuiBox {
    pub rows: Vec<BoxRow>,
    pub empty: Option<SharedString>,
}

/// A row accepts controls, text and notices supplied by the caller.
pub enum BoxRow {
    Content(AnyElement),
    Control(AnyElement),
    /// A row joined to the setting above it, with no separator between them.
    Nested(AnyElement),
    Notice(AnyElement),
}

impl GpuiBox {
    pub fn element(self, theme: GpuiTheme, window: &Window, cx: &App) -> Div {
        if self.rows.is_empty() {
            return match self.empty {
                Some(message) => surface(theme)
                    .min_h(px(108.))
                    .items_center()
                    .justify_center()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(message, cx)),
                None => div(),
            };
        }

        surface(theme).children(self.rows.into_iter().enumerate().flat_map(|(index, row)| {
            let separator = (index > 0 && !matches!(row, BoxRow::Nested(_)))
                .then(|| row_separator(theme, window).px(ThemeSpace::GROUP).into_any_element());
            [separator, Some(row.element())].into_iter().flatten()
        }))
    }
}

impl BoxRow {
    fn element(self) -> AnyElement {
        match self {
            Self::Content(content) => row_content().child(content).into_any_element(),
            Self::Control(control) | Self::Nested(control) => control,
            Self::Notice(notice) => {
                div().px(ThemeSpace::GROUP).pb(ThemeSpace::GROUP).child(notice).into_any_element()
            }
        }
    }
}

pub(super) fn row_content() -> Div {
    div()
        .flex()
        .items_center()
        .min_h(ROW_HEIGHT)
        .px(ThemeSpace::GROUP)
        .py(ThemeSpace::RELATED + ThemeSpace::LINE)
}

pub(super) fn row_separator(theme: GpuiTheme, window: &Window) -> Div {
    div().opacity(0.6).child(GpuiDivider::horizontal().element(theme, window))
}

fn surface(theme: GpuiTheme) -> Div {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .w_full()
        .flex()
        .flex_col()
        .rounded(ThemeRadius::CARD)
        .bg(theme.surfaces().surface)
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
}
