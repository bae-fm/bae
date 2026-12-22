use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ParentElement, SharedString, Styled, Window,
};

use crate::GpuiRadio;

pub struct GpuiPictureChoice {
    pub group: ChoiceGroup,
    pub choices: Vec<Choice>,
}

impl GpuiPictureChoice {
    pub fn element(
        self,
        picture: impl Fn(&Choice) -> AnyElement,
        choose: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let direction = self.group.direction;
        let theme = self.group.theme;
        self.group.element(
            direction.row(div()).items_start().gap(ThemeSpace::SECTION),
            self.choices,
            |_, choice, selected| {
                let frame = div().relative().child(picture(choice)).when(selected, |frame| {
                    frame.child(
                        div()
                            .absolute()
                            .inset(px(-4.))
                            .rounded(ThemeRadius::CONTROL + px(3.))
                            .border(px(2.))
                            .border_color(theme.accent_colors().fill),
                    )
                });
                let name = direction
                    .row(GpuiThemeTextStyle::BODY.styled_div(true))
                    .items_center()
                    .gap(ThemeSpace::COMPACT)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(GpuiRadio::mark(selected, theme))
                    .child(direction.line(&choice.label));
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .rounded(ThemeRadius::CONTROL)
                    .child(frame)
                    .child(name)
            },
            choose,
            window,
            cx,
        )
    }
}
