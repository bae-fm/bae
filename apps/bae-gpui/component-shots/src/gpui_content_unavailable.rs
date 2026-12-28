use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.content-unavailable.title", |_, cx| pane(None, false, cx)),
    component("gpui.component.content-unavailable.description", |_, cx| {
        pane(Some("Import some music to get started"), false, cx)
    }),
    component("gpui.component.content-unavailable.actions", |_, cx| {
        pane(Some("Import some music to get started"), true, cx)
    }),
];

fn pane(description: Option<&'static str>, actions: bool, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let actions = if actions {
        [("import-folder", "Import folder…"), ("discogs-key", "Add Discogs key…")]
            .into_iter()
            .map(|(id, label)| {
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new(id, label, &cx.focus_handle()),
                        theme,
                        ButtonAction::Press,
                        |_, _| (),
                        cx,
                    )
            })
            .collect()
    } else {
        Vec::new()
    };
    preview(
        GpuiContentUnavailable {
            title: "No albums".into(),
            description: description.map(Into::into),
            actions,
        }
        .element(theme, cx),
    )
}
