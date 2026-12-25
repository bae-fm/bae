use bae_gpui_bae_kit::theme::{
    GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiErrorLine};
use bae_gpui_components::GpuiPortField;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, AppContext, ParentElement, Styled, Task, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.port-field.port", |w, cx| draw(false, w, cx)),
    component("gpui.component.port-field.error", |w, cx| draw(true, w, cx)),
];

fn draw(invalid: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let window_theme = GpuiWindowTheme::fixed(theme, cx);
    let strings = cx.new(|_| look.strings());
    let field = GpuiPortField::stored(
        "port",
        "4533".into(),
        window_theme,
        &strings,
        |_, _, _| Task::ready(Ok(())),
        window,
        cx,
    );
    field.read(cx).editor().clone().update(cx, |editor, cx| editor.set_invalid(invalid, cx));
    preview(
        div()
            .w_full()
            .rounded(ThemeRadius::CARD)
            .bg(theme.surfaces().surface)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::RELATED + ThemeSpace::LINE)
            .flex()
            .items_center()
            .justify_between()
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .flex()
                    .items_start()
                    .flex_col()
                    .gap(ThemeSpace::INLINE)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shown_text("Port", cx))
                    .when(invalid, |row| {
                        row.child(GpuiErrorLine::element(
                            "port-error",
                            "Another app is using this port.",
                            theme,
                            cx,
                        ))
                    }),
            )
            .child(GpuiPortField::element(field, window)),
    )
}
