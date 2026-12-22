use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    div, px, AnyElement, App, Div, InteractiveElement, ParentElement, SharedString, Styled,
};

pub struct GpuiStep {
    pub title: SharedString,
    pub text: Option<SharedString>,
    pub theme: GpuiTheme,
}

impl GpuiStep {
    pub fn element(
        self,
        title_selector: &'static str,
        content: impl IntoIterator<Item = AnyElement>,
        cx: &App,
    ) -> Div {
        let heading = div()
            .max_w(px(440.))
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .gap(ThemeSpace::COMPACT)
            .child(
                GpuiThemeTextStyle::TITLE
                    .styled_div(true)
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .debug_selector(|| title_selector.into())
                    .child(shot_text(self.title, cx)),
            )
            .children(self.text.map(|text| {
                div()
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(text, cx))
            }));

        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .size_full()
            .px(ThemeSpace::PAGE)
            .pt(ThemeSpace::PAGE + ThemeSpace::SECTION)
            .pb(ThemeSpace::PAGE)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(ThemeSpace::SECTION)
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(heading)
            .children(content)
    }
}

pub struct GpuiStepActions;

impl GpuiStepActions {
    pub fn element(actions: impl IntoIterator<Item = AnyElement>) -> Div {
        div().flex().items_center().justify_center().gap(ThemeSpace::RELATED).children(actions)
    }
}
