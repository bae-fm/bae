use bae_gpui_components::GpuiModalHeader;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::{
    gpui_sheet_footer::button,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.modal-header.default", |_, cx| header(false, cx)),
    component("gpui.component.modal-header.large", |_, cx| header(true, cx)),
];

fn header(large: bool, cx: &App) -> AnyElement {
    preview(GpuiModalHeader {
        title: "Edit release".into(),
        subtitle: Some("Low Tide Hours · CD".into()),
        large,
        actions: vec![button("close", "Close", false, cx)],
        theme: BaeShotLook::COMPONENT.theme(),
    })
}
