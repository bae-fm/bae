//! A way to answer a folder other than picking a row.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton,
};
use gpui::{
    div, AnyElement, App, ElementId, FocusHandle, IntoElement, ParentElement, SharedString, Styled,
    Window,
};

/// The button, and what it does beneath it.
pub struct GpuiAnswerAction<'a> {
    pub id: ElementId,
    pub title: SharedString,
    pub subtitle: SharedString,
    /// While bae imports the folder.
    pub off: bool,
    pub focus: &'a FocusHandle,
}

impl GpuiAnswerAction<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        press: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let control = Control::new(self.id, self.title, self.focus).enabled(!self.off);
        let button =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Small, ButtonTone::Inherited)
                .element(control, theme, ButtonAction::Press, press, cx);
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(ThemeSpace::LINE)
            .child(button)
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                    .child(shown_text(self.subtitle, cx)),
            )
            .into_any_element()
    }
}
