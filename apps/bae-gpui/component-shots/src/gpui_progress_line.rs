use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle};
use bae_gpui_bae_kit_views::TickingLabel;
use bae_gpui_components::{GpuiProgress, GpuiProgressLine, ProgressFill, ProgressLineForm};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, AppContext, TextAlign, Window};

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
    cx: &mut App,
) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let bar = GpuiProgress::bar("progress-line-track", phase.into(), fill, theme, |_, _, _| (), cx);
    let count = count.map(|count| {
        let style = GpuiThemeTextStyle::BODY;
        cx.new(|cx| {
            let mut label = TickingLabel::new(
                count.into(),
                style.tabular_font(),
                style.size,
                style.line_height.expect("body text has a line height"),
                theme.color(GpuiThemeColor::TEXT_SECONDARY).into(),
                TextAlign::Right,
                |bug| panic!("{bug}"),
            );
            label.show(count.into(), cx);
            label
        })
    });
    let form = ProgressLineForm::Sized { width: px(320.), count };
    let line = GpuiProgressLine { phase: phase.into(), form };
    preview(line.element(bar, theme, window, cx))
}
