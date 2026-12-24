use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use gpui::{
    div, prelude::FluentBuilder, px, BoxShadow, Div, InteractiveElement, IntoElement,
    ParentElement, Styled, Window,
};

use crate::{css_shadow::css_shadow, window_frame::WindowFrame};

/// Center a modal face over its window and keep pointer input off the window below it.
pub fn modal_overlay(
    face: impl IntoElement,
    theme: GpuiTheme,
    scrim: bool,
    window: &Window,
) -> Div {
    WindowFrame::for_window(window)
        .round(div())
        .absolute()
        .inset_0()
        .occlude()
        .when(scrim, |view| view.bg(theme.color(GpuiThemeColor::SCRIM)))
        .flex()
        .items_center()
        .justify_center()
        .child(face)
}

/// The shadow under an alert's or a sheet's face.
pub fn face_shadow(theme: GpuiTheme) -> Vec<BoxShadow> {
    vec![css_shadow(theme.color(GpuiThemeColor::SHADOW), px(10.), px(30.), px(0.))]
}

/// The shadow under a raised face, as under a menu or a dragged track row.
pub fn raised_shadow(theme: GpuiTheme) -> Vec<BoxShadow> {
    vec![css_shadow(theme.color(GpuiThemeColor::SHADOW), px(8.), px(24.), px(0.))]
}
