use std::ops::Range;

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled,
};

pub struct GpuiToken {
    name: SharedString,
}

impl GpuiToken {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self { name: name.into() }
    }

    pub fn name_in(&self, range: Range<usize>) -> Option<&str> {
        self.name.get(range)
    }

    pub fn element(
        &self,
        id: impl Into<ElementId>,
        theme: GpuiTheme,
        text: GpuiThemeTextStyle,
        cx: &App,
    ) -> impl IntoElement {
        text.styled_div(true)
            .id(id)
            .role(Role::Label)
            .aria_value(self.name.clone())
            .flex_none()
            .mx(ThemeSpace::LINE)
            .px(ThemeSpace::RELATED)
            .rounded(ThemeRadius::CHIP)
            .bg(theme.accent().opacity(ThemeOpacity::TINT))
            .text_color(theme.accent())
            .child(shot_text(self.name.clone(), cx))
    }
}
