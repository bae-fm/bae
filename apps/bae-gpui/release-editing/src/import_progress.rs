//! A running import's step over its bar, which follows the candidate's percent stream.
//!
//! The step is the row's, which the list's live query delivers as the worker writes each one. The
//! import percents' stream hands the bar each new percent, and the bar glides to it with no
//! render of the view that shows the line. A step with no percent, as one that waits, moves as a
//! wait of no known length.

use bae_gpui_bae_kit::{
    bridge_words::bridge_import_step_line, strings::Strings, theme::GpuiWindowTheme,
    BridgeImportStep,
};
use bae_gpui_bae_kit_store::LatestSource;
use bae_gpui_components::{GpuiProgressContainer, ProgressLook};
use gpui::{div, App, AppContext as _, Entity, IntoElement};

/// A list row's line of a running import: its step and the bar beside it.
pub fn import_progress_line(
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    percents: &LatestSource<u32>,
    step: &BridgeImportStep,
    cx: &mut App,
) -> Entity<GpuiProgressContainer> {
    following(strings, theme, ProgressLook::Inline, percents, step, cx)
}

/// The importing pane's progress: the step over a bar as wide as the pane.
pub fn import_progress(
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    percents: &LatestSource<u32>,
    step: &BridgeImportStep,
    cx: &mut App,
) -> Entity<GpuiProgressContainer> {
    following(strings, theme, ProgressLook::Line, percents, step, cx)
}

fn following(
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    look: ProgressLook,
    percents: &LatestSource<u32>,
    step: &BridgeImportStep,
    cx: &mut App,
) -> Entity<GpuiProgressContainer> {
    let view = cx.new(|cx| {
        GpuiProgressContainer::new(strings, theme, look, |_, _| div().into_any_element(), cx)
    });
    follow_import(&view, percents, step, cx);
    view
}

/// Show the import's `step` over the share `percents` has reached of it, and follow that share.
pub fn follow_import(
    view: &Entity<GpuiProgressContainer>,
    percents: &LatestSource<u32>,
    step: &BridgeImportStep,
    cx: &mut App,
) {
    GpuiProgressContainer::follow_percent(view, percents, bridge_import_step_line(step), cx);
}
