use bae_gpui_bae_kit_views::{GpuiProgress, ProgressFill};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.progress.length-unknown", |_, cx| {
        labelled(ProgressFill::Sweeping(0. ..0.3), cx)
    }),
    component("gpui.component.progress.length-known", |_, cx| {
        labelled(ProgressFill::Counted(0.3), cx)
    }),
    component("gpui.component.progress.named-only", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        preview(div().w_full().child(GpuiProgress::bar(
            "upload-progress",
            "Uploading".into(),
            ProgressFill::Counted(0.3),
            theme,
            |_, _, _| (),
            cx,
        )))
    }),
];

fn labelled(progress: ProgressFill, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let label = "Uploading…";
    let bar = GpuiProgress::bar("upload-progress", label.into(), progress, theme, |_, _, _| (), cx);
    preview(GpuiProgress::labelled(label.into(), bar, theme, cx).w_full())
}
