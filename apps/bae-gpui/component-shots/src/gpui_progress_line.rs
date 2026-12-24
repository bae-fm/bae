use bae_gpui_components::{GpuiProgress, GpuiProgressLine, ProgressFill, ProgressLineForm};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, Window};

use crate::scenes::{component, preview, ComponentDraw};

const KNOWN: ProgressFill = ProgressFill::Counted(112. / 130.);

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.progress-line.with-a-count", |window, cx| {
        line("Identifying", Some("112 / 130"), KNOWN, window, cx)
    }),
    component("gpui.component.progress-line.no-count", |window, cx| {
        line("Identifying", None, KNOWN, window, cx)
    }),
    component("gpui.component.progress-line.no-known-length", |window, cx| {
        line("Identifying", None, ProgressFill::Indeterminate, window, cx)
    }),
    component("gpui.component.progress-line.upload", |window, cx| {
        line("Uploading", None, KNOWN, window, cx)
    }),
    component("gpui.component.progress-line.long-phase", |window, cx| {
        line(
            "Identifying releases from the audio files in the folders you selected",
            None,
            KNOWN,
            window,
            cx,
        )
    }),
];

fn line(
    phase: &'static str,
    count: Option<&'static str>,
    fill: ProgressFill,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let bar = GpuiProgress::bar("progress-line-track", phase.into(), fill, theme, |_, _, _| (), cx);
    let form = ProgressLineForm::Sized { width: px(320.), count: count.map(Into::into) };
    let line = GpuiProgressLine { phase: phase.into(), form };
    preview(line.element(bar, theme, window, cx))
}
