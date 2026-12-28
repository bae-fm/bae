use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, FocusHandle, ParentElement, Styled};

use crate::scenes::{component, keyboard_focus, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 14] = [
    component("gpui.component.button.sizes", |_, cx| {
        let row = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(draw(
                "small",
                "Small",
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Small, ButtonTone::Inherited),
                true,
                ButtonAction::Press,
                cx,
            ))
            .child(draw(
                "regular",
                "Regular",
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited),
                true,
                ButtonAction::Press,
                cx,
            ))
            .child(draw(
                "large",
                "Large",
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Large, ButtonTone::Inherited),
                true,
                ButtonAction::Press,
                cx,
            ));
        preview(row)
    }),
    component("gpui.component.button.primary", |_, cx| {
        setup(GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited), cx)
    }),
    component("gpui.component.button.secondary", |_, cx| {
        setup(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            cx,
        )
    }),
    component("gpui.component.button.destructive", |_, cx| {
        setup(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Destructive),
            cx,
        )
    }),
    component("gpui.component.button.borderless", |_, cx| {
        setup(
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Inherited),
            cx,
        )
    }),
    component("gpui.component.button.borderless-neutral", |_, cx| {
        preview(draw(
            "cancel",
            "Cancel",
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Neutral),
            true,
            ButtonAction::Press,
            cx,
        ))
    }),
    component("gpui.component.button.off", |_, cx| {
        preview(draw(
            "set-up",
            "Set up",
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited),
            false,
            ButtonAction::Press,
            cx,
        ))
    }),
    component("gpui.component.button.icon", |_, cx| {
        preview(
            div()
                .flex()
                .gap(px(8.))
                .child(draw(
                    "copy",
                    "Copy",
                    GpuiButton::new(
                        ButtonKind::Icon("content_copy.svg"),
                        ButtonSize::Regular,
                        ButtonTone::Inherited,
                    ),
                    true,
                    ButtonAction::Press,
                    cx,
                ))
                .child(draw(
                    "copied",
                    "Copied",
                    GpuiButton::new(
                        ButtonKind::Icon("check.svg"),
                        ButtonSize::Regular,
                        ButtonTone::Inherited,
                    ),
                    true,
                    ButtonAction::Press,
                    cx,
                )),
        )
    }),
    component("gpui.component.button.menu", |_, cx| {
        preview(draw(
            "set-up",
            "Set up",
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            true,
            ButtonAction::Menu { expanded: false },
            cx,
        ))
    }),
    component("gpui.component.button.muted", |_, cx| {
        setup(GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Muted), cx)
    }),
    component("gpui.component.button.stage", |_, cx| {
        let stage =
            BaeShotLook::COMPONENT.theme().color(bae_gpui_bae_kit::theme::GpuiThemeColor::BACKDROP);
        preview(div().bg(stage).p(px(8.)).child(draw(
            "set-up",
            "Set up",
            GpuiButton {
                stage: true,
                ..GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
            },
            true,
            ButtonAction::Press,
            cx,
        )))
    }),
    component("gpui.component.button.size-alert", |_, cx| {
        setup(GpuiButton::new(ButtonKind::Secondary, ButtonSize::Alert, ButtonTone::Inherited), cx)
    }),
    component("gpui.component.button.tinted", |_, cx| {
        setup(
            GpuiButton {
                tinted: true,
                ..GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
            },
            cx,
        )
    }),
    component("gpui.component.button.focused", |window, cx| {
        let focus = keyboard_focus(window, cx);
        preview(set_up(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            &focus,
            cx,
        ))
    }),
];

fn setup(button: GpuiButton, cx: &App) -> AnyElement {
    preview(draw("set-up", "Set up", button, true, ButtonAction::Press, cx))
}

fn set_up(button: GpuiButton, focus: &FocusHandle, cx: &App) -> AnyElement {
    button.element(
        Control::new("set-up", "Set up", focus),
        BaeShotLook::COMPONENT.theme(),
        ButtonAction::Press,
        |_, _| {},
        cx,
    )
}

fn draw(
    id: &'static str,
    label: &'static str,
    button: GpuiButton,
    enabled: bool,
    action: ButtonAction,
    cx: &App,
) -> AnyElement {
    button.element(
        Control::new(id, label, &cx.focus_handle()).enabled(enabled),
        BaeShotLook::COMPONENT.theme(),
        action,
        |_, _| {},
        cx,
    )
}
