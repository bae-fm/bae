use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::{
    control::Control, modal_overlay, AlertButtonRole, GpuiAlert, GpuiAlertButton, GpuiCheckbox,
    GpuiErrorDetails,
};
use bae_gpui_components::{GpuiSheet, SheetLayout};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, SharedString};

use crate::{
    gpui_sheet::preview_window,
    scenes::{component, ComponentDraw},
};

const TITLE: &str = "Remove Home music from this computer?";
const MESSAGE: &str = "The library will remain in the cloud and on your other devices.";

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.alert.two-buttons", |_, cx| {
        alert(TITLE, MESSAGE, choices(cx), true, None, None, cx)
    }),
    component("gpui.component.alert.destructive", |_, cx| {
        let actions =
            vec![button("remove", "Remove", AlertButtonRole::Destructive, cx), cancel(cx)];
        alert(TITLE, MESSAGE, actions, true, None, None, cx)
    }),
    component("gpui.component.alert.centred", |_, cx| {
        alert(
            "Remove Home music?",
            "The library stays in the cloud.",
            choices(cx),
            true,
            None,
            None,
            cx,
        )
    }),
    component("gpui.component.alert.stacked", |_, cx| {
        let actions = vec![
            button("remove", "Remove", AlertButtonRole::Action, cx),
            button("details", "Details…", AlertButtonRole::Action, cx),
            cancel(cx),
        ];
        alert(TITLE, MESSAGE, actions, true, None, None, cx)
    }),
    component("gpui.component.alert.label-too-wide", |_, cx| {
        let actions = vec![
            button("remove", "Remove from this computer", AlertButtonRole::Action, cx),
            cancel(cx),
        ];
        alert(TITLE, MESSAGE, actions, true, None, None, cx)
    }),
    component("gpui.component.alert.long-message", |_, cx| {
        alert(TITLE, [MESSAGE; 8].join("\n"), choices(cx), true, None, None, cx)
    }),
    component("gpui.component.alert.suppression", |_, cx| {
        let suppression = GpuiCheckbox {
            control: Control::new("suppress", "Do not show this again", &cx.focus_handle()),
            checked: false,
            alert: true,
            theme: BaeShotLook::COMPONENT.theme(),
        }
        .on_change(|_, _, _| {}, cx);
        alert(TITLE, MESSAGE, choices(cx), true, None, Some(suppression), cx)
    }),
    component("gpui.component.alert.details", |_, cx| {
        let details = GpuiErrorDetails::new(
            "SqliteFailure(DatabaseBusy)\ndatabase is locked".into(),
            None,
            "Copy details".into(),
            cx.focus_handle(),
            TextDirection::LeftToRight,
        );
        alert(TITLE, MESSAGE, choices(cx), true, Some(details), None, cx)
    }),
    component("gpui.component.alert.spinner", |_, cx| {
        preview_window(cx)
            .child(GpuiAlert {
                theme: BaeShotLook::COMPONENT.theme(),
                title: TITLE.into(),
                message: Some(MESSAGE.into()),
                spinner: true,
                details: None,
                suppression: None,
                actions: choices(cx),
                bundled_fonts: true,
                dimmed: true,
            })
            .into_any_element()
    }),
    component("gpui.component.alert.over-a-sheet", |window, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let sheet = GpuiSheet {
            width: px(600.),
            layout: SheetLayout::Fixed { height: px(280.), name: None },
            content: div().into_any_element(),
            footer: None,
            theme,
            dimmed: true,
        };
        preview_window(cx)
            .child(modal_overlay(sheet, theme, true, window))
            .child(GpuiAlert {
                theme,
                title: TITLE.into(),
                message: Some(MESSAGE.into()),
                actions: choices(cx),
                spinner: false,
                details: None,
                suppression: None,
                bundled_fonts: true,
                dimmed: false,
            })
            .into_any_element()
    }),
    component("gpui.component.alert.undimmed", |_, cx| {
        alert(TITLE, MESSAGE, choices(cx), false, None, None, cx)
    }),
];

fn button(
    id: &'static str,
    label: &'static str,
    role: AlertButtonRole,
    cx: &App,
) -> GpuiAlertButton {
    GpuiAlertButton::new(Control::new(id, label, &cx.focus_handle()), role, |_, _| {})
}

fn cancel(cx: &App) -> GpuiAlertButton {
    button("cancel", "Cancel", AlertButtonRole::Cancel, cx)
}

fn choices(cx: &App) -> Vec<GpuiAlertButton> {
    vec![button("remove", "Remove", AlertButtonRole::Action, cx), cancel(cx)]
}

fn alert(
    title: &'static str,
    message: impl Into<SharedString>,
    actions: Vec<GpuiAlertButton>,
    dimmed: bool,
    details: Option<GpuiErrorDetails>,
    suppression: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    preview_window(cx)
        .child(GpuiAlert {
            theme: BaeShotLook::COMPONENT.theme(),
            title: title.into(),
            message: Some(message.into()),
            spinner: false,
            details,
            suppression,
            actions,
            bundled_fonts: true,
            dimmed,
        })
        .into_any_element()
}
