use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use gpui::{
    div, prelude::FluentBuilder, Div, InteractiveElement, IntoElement, ParentElement, Styled,
};

/// Center a modal face over its window and keep pointer input off the window below it.
pub fn modal_overlay(face: impl IntoElement, theme: GpuiTheme, scrim: bool) -> Div {
    div()
        .absolute()
        .inset_0()
        .occlude()
        .when(scrim, |view| view.bg(theme.color(GpuiThemeColor::SCRIM)))
        .flex()
        .items_center()
        .justify_center()
        .child(face)
}
