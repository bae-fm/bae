use std::rc::Rc;

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeOpacity, ThemeRadius, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, ControlElement},
    shot_elements::{Role as ShotRole, Semantics},
};
use gpui::{
    div, linear_color_stop, linear_gradient, prelude::FluentBuilder, px, AccessibleAction,
    AnyElement, App, InteractiveElement, ParentElement, Role, StatefulInteractiveElement, Styled,
    Window,
};

pub struct GpuiStepper {
    pub control: Control,
    pub value: i32,
    pub theme: GpuiTheme,
}

impl GpuiStepper {
    pub fn on_change(
        self,
        step: impl Fn(i32, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { control, value, theme } = self;
        let value = value.clamp(1, 99);
        let can_increase = control.enabled && value < 99;
        let can_decrease = control.enabled && value > 1;
        let step = Rc::new(step);
        let up = step.clone();
        let down = step.clone();
        let keyboard = step.clone();
        let view = div()
            .w(px(16.))
            .h(px(22.))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded(ThemeRadius::CHIP)
            .border_1()
            .border_color(gpui::transparent_black())
            .when(!control.enabled, |view| view.opacity(ThemeOpacity::OFF))
            .child(arrow("increase", "expand_less.svg", can_increase, theme, move |window, cx| {
                up(value + 1, window, cx)
            }))
            .child(arrow("decrease", "expand_more.svg", can_decrease, theme, move |window, cx| {
                down(value - 1, window, cx)
            }))
            .child(div().absolute().inset_0().flex().items_center().justify_center().child(
                div().w(px(10.)).h(ThemeSpace::HAIRLINE).bg(linear_gradient(
                    180.,
                    linear_color_stop(theme.color(GpuiThemeColor::HAIRLINE_STRONG), 0.),
                    linear_color_stop(theme.color(GpuiThemeColor::HAIRLINE), 1.),
                )),
            ));
        let more = step.clone();
        let view = control
            .element(view, Role::SpinButton, theme)
            .aria_numeric_value(value.into())
            .aria_min_numeric_value(1.)
            .aria_max_numeric_value(99.)
            .aria_numeric_value_step(1.)
            .when(can_increase, |view| {
                view.on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    more(value + 1, window, cx)
                })
            })
            .when(can_decrease, |view| {
                view.on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    step(value - 1, window, cx)
                })
            })
            .when(control.enabled, |view| {
                view.on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "up" if can_increase => keyboard(value + 1, window, cx),
                        "down" if can_decrease => keyboard(value - 1, window, cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                })
            });
        let mut semantics = Semantics::new(ShotRole::Stepper, "SpinButton");
        semantics.enabled = control.enabled;
        semantics.label = Some(control.label.to_string());
        semantics.value = Some(value.to_string());
        ControlElement::state(view, control.enabled).observed(semantics, cx)
    }
}

fn arrow(
    id: &'static str,
    icon: &'static str,
    enabled: bool,
    theme: GpuiTheme,
    action: impl Fn(&mut Window, &mut App) + 'static,
) -> impl gpui::IntoElement {
    let text = theme.color(GpuiThemeColor::TEXT_PRIMARY);
    div()
        .id(id)
        .w(px(17.))
        .h(px(10.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::Rgba { a: if enabled { 0.08 } else { 0.04 }, ..text })
        .when(id == "increase", |view| view.rounded_t(ThemeRadius::CHIP))
        .when(id == "decrease", |view| view.rounded_b(ThemeRadius::CHIP))
        .when(enabled, |view| {
            view.cursor_pointer().on_click(move |_, window, cx| action(window, cx))
        })
        .child(symbol(
            icon,
            GpuiThemeIcon::CHIP.symbol_size(),
            text.opacity(if enabled { 0.90 } else { 0.26 }),
        ))
}
