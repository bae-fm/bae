use std::cell::RefCell;

use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ParentElement, SharedString, Styled, Window,
};

use crate::GpuiRadio;

pub struct GpuiPictureChoice {
    pub group: ChoiceGroup,
    /// Each choice with the picture that shows it.
    pub choices: Vec<(Choice, AnyElement)>,
}

impl GpuiPictureChoice {
    pub fn element(
        self,
        choose: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let direction = self.group.direction;
        let theme = self.group.theme;
        let (choices, pictures): (Vec<_>, Vec<_>) = self.choices.into_iter().unzip();
        // The group draws each choice once, which takes that choice's picture.
        let pictures: Vec<_> =
            pictures.into_iter().map(|picture| RefCell::new(Some(picture))).collect();
        self.group.element(
            div().flex().items_start().gap(ThemeSpace::SECTION),
            choices,
            move |index, choice, selected| {
                let picture = pictures[index].take().expect("the group draws a choice once");
                let frame = div().relative().child(picture).when(selected, |frame| {
                    frame.child(
                        div()
                            .absolute()
                            .inset(px(-4.))
                            .rounded(ThemeRadius::CONTROL + px(3.))
                            .border(px(2.))
                            .border_color(theme.accent_colors().fill),
                    )
                });
                let name = GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .flex()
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
