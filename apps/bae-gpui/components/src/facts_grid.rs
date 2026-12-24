use std::sync::{Arc, LazyLock};

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    div, prelude::FluentBuilder, px, App, Div, ElementId, FontFeatures, ParentElement,
    SharedString, Styled,
};

use crate::SelectableText;

pub(crate) static TABULAR: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".into(), 1)])));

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
    pub fn element(self, theme: GpuiTheme, direction: TextDirection, cx: &App) -> Div {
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
                direction
                    .row(div())
                    .gap(ThemeSpace::GROUP)
                    .items_baseline()
                    .child(
                        div()
                            .w(width)
                            .flex_none()
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .when(direction.is_rtl(), |label| label.text_right())
                            .child(shot_text(fact.label, cx)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(fact.numeric, |value| value.font_features(TABULAR.clone()))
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
