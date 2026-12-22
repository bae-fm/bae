use bae_gpui_bae_kit::theme::GpuiThemeIcon;
use bae_gpui_bae_kit_views::{control::Control, ButtonAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

const RESTING: IconButtonLook = IconButtonLook::Hover { active: false, faint: false };

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.icon-button.resting", |_, cx| {
        draw(RESTING, GpuiThemeIcon::LARGE, true, ButtonAction::Press, cx)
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
    component("gpui.component.icon-button.boxed", |_, cx| {
        draw(
            IconButtonLook::Boxed { small: false },
            GpuiThemeIcon::LARGE,
            true,
            ButtonAction::Press,
            cx,
        )
    }),
    component("gpui.component.icon-button.off", |_, cx| {
        draw(RESTING, GpuiThemeIcon::LARGE, false, ButtonAction::Press, cx)
    }),
    component("gpui.component.icon-button.menu", |_, cx| {
        draw(RESTING, GpuiThemeIcon::LARGE, true, ButtonAction::Menu { expanded: false }, cx)
    }),
];

fn draw(
    look: IconButtonLook,
    size: GpuiThemeIcon,
    enabled: bool,
    action: ButtonAction,
    cx: &App,
) -> AnyElement {
    preview(
        GpuiIconButton {
            control: Control::new("shuffle", "Shuffle", &cx.focus_handle()).enabled(enabled),
            icon: "shuffle.svg",
            icon_size: size,
            help: None,
            look,
            theme: BaeShotLook::COMPONENT.theme(),
        }
        .element(action, |_, _| {}, cx),
    )
}
