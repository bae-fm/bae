use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiAlert, GpuiButton,
    GpuiErrorDetails,
};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Tiling};

use crate::scenes::{component, ComponentDraw};

const TITLE: &str = "Remove Home music from this computer?";
const MESSAGE: &str = "The library will remain in the cloud and on your other devices.";

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.alert.two-buttons", |_, cx| {
        alert(TITLE, MESSAGE, ButtonTone::Inherited, true, None, cx)
    }),
    component("gpui.component.alert.destructive", |_, cx| {
        alert(TITLE, MESSAGE, ButtonTone::Destructive, true, None, cx)
    }),
    component("gpui.component.alert.centred", |_, cx| {
        alert(
            "Remove Home music?",
            "The library stays in the cloud.",
            ButtonTone::Inherited,
            true,
            None,
            cx,
        )
    }),
    component("gpui.component.alert.details", |_, cx| {
        let details = GpuiErrorDetails {
            causes: "SqliteFailure(DatabaseBusy)\ndatabase is locked".into(),
            excerpt: None,
            copy_label: "Copy details".into(),
            copy_focus: cx.focus_handle(),
        };
        alert(TITLE, MESSAGE, ButtonTone::Inherited, true, Some(details), cx)
    }),
    component("gpui.component.alert.undimmed", |_, cx| {
        alert(TITLE, MESSAGE, ButtonTone::Inherited, false, None, cx)
    }),
];

fn alert(
    title: &'static str,
    message: &'static str,
    tone: ButtonTone,
    dimmed: bool,
    details: Option<GpuiErrorDetails>,
    cx: &App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let cancel = GpuiButton { size: ButtonSize::Alert, ..Default::default() }.element(
        Control::new("cancel", "Cancel", &cx.focus_handle()),
        theme,
        ButtonAction::Press,
        |_, _| (),
        cx,
    );
    let kind = if matches!(tone, ButtonTone::Destructive) {
        ButtonKind::Secondary
    } else {
        ButtonKind::Primary
    };
    let remove = GpuiButton { kind, tone, size: ButtonSize::Alert, ..Default::default() }.element(
        Control::new("remove", "Remove", &cx.focus_handle()),
        theme,
        ButtonAction::Default,
        |_, _| (),
        cx,
    );
    GpuiWindow::new(cx)
        .frame(
            WindowFrame::Client {
                maximized: false,
                tiling: Tiling::default(),
                resizable: true,
                minimizable: true,
            },
            div(),
            None,
            theme,
            &look.strings(),
            cx,
        )
        .child(GpuiAlert {
            theme,
            title: title.into(),
            message: message.into(),
            details,
            actions: vec![cancel, remove],
            bundled_fonts: true,
            dimmed,
        })
        .into_any_element()
}
