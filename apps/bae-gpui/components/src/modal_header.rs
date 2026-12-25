use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiDivider};
use gpui::{
    div, AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

/// The title and trailing controls on a modal editor or viewer.
#[derive(IntoElement)]
pub struct GpuiModalHeader {
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub large: bool,
    pub actions: Vec<AnyElement>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiModalHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title =
            if self.large { GpuiThemeTextStyle::TITLE } else { GpuiThemeTextStyle::HEADING };
        let heading = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .text_align(window.text_start())
            .child(title.styled_div(true).child(shown_text(self.title, cx)))
            .children(self.subtitle.map(|subtitle| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .truncate()
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(subtitle, cx))
            }));
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .py(ThemeSpace::GROUP + ThemeSpace::LINE)
                    .px(ThemeSpace::EDGE)
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(heading)
                    .children(self.actions),
            )
            .child(GpuiDivider::horizontal().element(self.theme, window))
    }
}
