use std::borrow::Cow;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeMessage};
use bae_gpui_bae_kit_services::ProgressStep;
use bae_gpui_bae_kit_store::LatestSource;
use bae_gpui_bae_kit_views::GpuiSpinner;
use bae_gpui_components::{
    GpuiProgressContainer, ProgressFill, ProgressLook, ProgressStep as ProgressLine,
};
use gpui::{App, AppContext, Entity, IntoElement};

/// The view of a call's `steps`, which shows `title` while no step runs.
pub(super) fn progress_view<S: ProgressStep>(
    title: fn(&Strings) -> Cow<'static, str>,
    steps: &LatestSource<S>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    cx: &mut App,
) -> Entity<GpuiProgressContainer> {
    let view = cx.new(|cx| {
        GpuiProgressContainer::new(
            strings,
            theme.clone(),
            ProgressLook::Stage,
            move |strings, cx| {
                GpuiSpinner::new(title(strings), theme.read(cx).theme()).into_any_element()
            },
            cx,
        )
    });
    GpuiProgressContainer::follow(
        &view,
        steps,
        |step: &S| ProgressLine {
            message: BridgeMessage { key: step.key().to_owned(), args: Vec::new() },
            fill: step.fraction().map_or(ProgressFill::Indeterminate, |fraction| {
                ProgressFill::Counted(fraction as f32)
            }),
        },
        cx,
    );
    view
}
