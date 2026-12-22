use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, ThemeSpace};
use gpui::{
    canvas, div, point, px, size, App, Bounds, Div, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, Stateful, StatefulInteractiveElement, Styled,
};

use crate::shot_elements::shot_text;

/// Button treatments used by alerts.
pub enum GpuiButton {
    Primary,
    Secondary,
    CopyIcon,
}

impl GpuiButton {
    pub fn element(
        self,
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        theme: GpuiTheme,
        cx: &App,
    ) -> Stateful<Div> {
        let accent = theme.accent_colors();
        let (fill, color) = match self {
            Self::Primary => (accent.selection, accent.on_fill),
            Self::Secondary => {
                (theme.surfaces().control, theme.color(GpuiThemeColor::TEXT_PRIMARY))
            }
            Self::CopyIcon => {
                (gpui::transparent_black().into(), theme.color(GpuiThemeColor::TEXT_SECONDARY))
            }
        };
        let button = div()
            .id(id)
            .debug_selector(|| id.to_owned())
            .role(Role::Button)
            .aria_label(label.clone())
            .track_focus(focus)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(fill)
            .text_color(color)
            .hover(|style| style.bg(fill.blend(theme.color(GpuiThemeColor::HOVER))))
            .active(|style| style.bg(fill.blend(theme.color(GpuiThemeColor::PRESSED))))
            .focus_visible(|style| style.border_color(theme.accent()));
        match self {
            Self::CopyIcon => button.size(px(20.)).flex_none().child(copy_icon(color)),
            _ => button.min_h(px(28.)).px(ThemeSpace::EDGE).flex_1().child(shot_text(label, cx)),
        }
    }
}

fn copy_icon(color: gpui::Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let stroke = px(1.3);
            let front = Bounds::new(bounds.origin + point(px(5.), px(4.)), size(px(8.), px(9.)));
            let back = Bounds::new(bounds.origin + point(px(2.), px(1.)), size(px(8.), px(9.)));
            window.paint_quad(gpui::quad(
                back,
                px(1.),
                gpui::transparent_black(),
                stroke,
                color,
                gpui::BorderStyle::Solid,
            ));
            window.paint_quad(gpui::quad(
                front,
                px(1.),
                gpui::transparent_black(),
                stroke,
                color,
                gpui::BorderStyle::Solid,
            ));
        },
    )
    .size(px(16.))
    .flex_none()
}
