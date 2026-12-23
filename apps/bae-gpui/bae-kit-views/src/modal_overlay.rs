use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use gpui::{
    div, point, prelude::FluentBuilder, px, BoxShadow, Div, InteractiveElement, IntoElement,
    ParentElement, Styled,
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

/// The shadow under an alert's or a sheet's face.
pub fn face_shadow(theme: GpuiTheme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.color(GpuiThemeColor::SHADOW).into(),
        offset: point(px(0.), px(10.)),
        blur_radius: px(30.),
        spread_radius: px(0.),
        inset: false,
    }]
}

/// The shadow under a raised face, as under a menu or a dragged track row.
pub fn raised_shadow(theme: GpuiTheme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.color(GpuiThemeColor::SHADOW).into(),
        offset: point(px(0.), px(8.)),
        blur_radius: px(24.),
        spread_radius: px(0.),
        inset: false,
    }]
}
