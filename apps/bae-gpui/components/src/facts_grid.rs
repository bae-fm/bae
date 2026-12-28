use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{
    div, prelude::FluentBuilder, px, App, Div, ElementId, ParentElement, SharedString, Styled,
};

use crate::SelectableText;

pub struct GpuiFact {
    pub id: ElementId,
    pub label: SharedString,
    pub value: SharedString,
    pub numeric: bool,
}

pub struct GpuiFactsGrid {
    pub facts: Vec<GpuiFact>,
    pub wide: bool,
}

impl GpuiFactsGrid {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Div {
        let (style, width, gap) = if self.wide {
            (GpuiThemeTextStyle::BODY, px(140.), ThemeSpace::INLINE)
        } else {
            (GpuiThemeTextStyle::DETAIL, px(84.), ThemeSpace::COMPACT)
        };
        style
            .styled_div(true)
            .flex()
            .flex_col()
            .gap(gap)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(self.facts.into_iter().map(|fact| {
                div()
                    .flex()
                    .gap(ThemeSpace::GROUP)
                    .items_baseline()
                    .child(
                        div()
                            .w(width)
                            .flex_none()
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shown_text(fact.label, cx)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(fact.numeric, |value| value.font(style.tabular_font()))
                            .child(SelectableText {
                                id: fact.id,
                                text: fact.value,
                                cut: None,
                                single_line: false,
                                theme,
                            }),
                    )
            }))
    }
}
