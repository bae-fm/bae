use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::GpuiSheetFooter;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.sheet-footer.plain", |_, cx| preview(footer(&[], cx))),
    component("gpui.component.sheet-footer.split", |_, cx| {
        preview(footer(&[("new-folder", "New folder…")], cx))
    }),
    component("gpui.component.sheet-footer.two-on-the-left", |_, cx| {
        preview(footer(&[("new-folder", "New folder…"), ("look-again", "Look again")], cx))
    }),
];

pub(super) fn footer(leading: &[(&'static str, &'static str)], cx: &App) -> GpuiSheetFooter {
    GpuiSheetFooter {
        leading: leading.iter().map(|&(id, title)| button(id, title, false, cx)).collect(),
        trailing: vec![button("cancel", "Cancel", false, cx), button("set-up", "Set up", true, cx)],
    }
}

pub(super) fn button(id: &'static str, label: &'static str, primary: bool, cx: &App) -> AnyElement {
    let kind = if primary { ButtonKind::Primary } else { ButtonKind::Secondary };
    GpuiButton::new(kind, ButtonSize::Regular, ButtonTone::Inherited).element(
        Control::new(id, label, &cx.focus_handle()),
        BaeShotLook::COMPONENT.theme(),
        ButtonAction::Press,
        |_, _| {},
        cx,
    )
}
