use bae_gpui_bae_kit::theme::{GpuiThemeIcon, ThemeSize};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{point, AnyElement, AnyWindowHandle, App, FocusHandle, HeadlessAppContext};

use crate::scenes::{component, keyboard_focus, preview, ComponentDraw};

const RESTING: IconButtonLook = IconButtonLook::Hover { active: false, faint: false };

pub(super) const BOXED_HOVER: Scene<ComponentDraw> =
    component("gpui.component.icon-button.boxed-hover", |_, cx| boxed(cx));

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.icon-button.resting", |_, cx| {
        draw(RESTING, GpuiThemeIcon::LARGE, true, ButtonAction::Press, cx)
    }),
    component("gpui.component.icon-button.focused", |window, cx| {
        let focus = keyboard_focus(window, cx);
        button(&focus, RESTING, GpuiThemeIcon::LARGE, true, ButtonAction::Press, cx)
    }),
    component("gpui.component.icon-button.active", |_, cx| {
        draw(
            IconButtonLook::Hover { active: true, faint: false },
            GpuiThemeIcon::LARGE,
            true,
            ButtonAction::Press,
            cx,
        )
    }),
    component("gpui.component.icon-button.faint", |_, cx| {
        draw(
            IconButtonLook::Hover { active: false, faint: true },
            GpuiThemeIcon::LARGE,
            true,
            ButtonAction::Press,
            cx,
        )
    }),
    component("gpui.component.icon-button.small", |_, cx| {
        draw(IconButtonLook::Small, GpuiThemeIcon::MEDIUM, true, ButtonAction::Press, cx)
    }),
    component("gpui.component.icon-button.boxed", |_, cx| boxed(cx)),
    BOXED_HOVER,
    component("gpui.component.icon-button.off", |_, cx| {
        draw(RESTING, GpuiThemeIcon::LARGE, false, ButtonAction::Press, cx)
    }),
    component("gpui.component.icon-button.menu", |_, cx| {
        draw(RESTING, GpuiThemeIcon::LARGE, true, ButtonAction::Menu { expanded: false }, cx)
    }),
];

pub(super) fn settle_boxed_hover(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        // The preview places the button at the left edge, centered vertically.
        let center = point(ThemeSize::HIT_TARGET / 2., window.viewport_size().height / 2.);
        window.simulate_mouse_move(center, cx);
    })
}

fn boxed(cx: &App) -> AnyElement {
    draw(
        IconButtonLook::Boxed { small: false },
        GpuiThemeIcon::LARGE,
        true,
        ButtonAction::Press,
        cx,
    )
}

fn draw(
    look: IconButtonLook,
    size: GpuiThemeIcon,
    enabled: bool,
    action: ButtonAction,
    cx: &App,
) -> AnyElement {
    button(&cx.focus_handle(), look, size, enabled, action, cx)
}

fn button(
    focus: &FocusHandle,
    look: IconButtonLook,
    size: GpuiThemeIcon,
    enabled: bool,
    action: ButtonAction,
    cx: &App,
) -> AnyElement {
    preview(
        GpuiIconButton {
            control: Control::new("shuffle", "Shuffle", focus).enabled(enabled),
            icon: "shuffle.svg",
            icon_size: size,
            help: None,
            value: None,
            look,
            theme: BaeShotLook::COMPONENT.theme(),
        }
        .element(action, |_, _| {}, cx),
    )
}
