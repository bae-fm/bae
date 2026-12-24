//! The line under a picked row that names the step core's read of the release is at.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCatalogApplyStep,
};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiProgress, GpuiProgressTrack, ProgressFill, ProgressStep};
use gpui::{div, App, Context, ElementId, Entity, IntoElement, Render, SharedString, Window};

use crate::pressing_row::under_line;

type ReadStep = dyn Fn(&App) -> Option<BridgeCatalogApplyStep>;

/// Reads the step where it draws it, so a new step renders none of the rows' data again.
pub struct GpuiPickStep {
    step: Box<ReadStep>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl GpuiPickStep {
    /// Draw the step `step` reads from `source`, again each time `source` changes.
    pub fn new<S: 'static>(
        source: &Entity<S>,
        step: impl Fn(&S) -> Option<BridgeCatalogApplyStep> + 'static,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(source, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let source = source.clone();
        Self { step: Box::new(move |cx| step(source.read(cx))), theme, strings }
    }
}

/// The bar of one step, which lives as long as the line names that step.
fn step_track(
    label: &SharedString,
    fill: ProgressFill,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiProgressTrack> {
    let key = ElementId::NamedChild(Arc::new("pick-step".into()), label.clone());
    let shown = label.clone();
    let track = window.use_keyed_state(key, cx, |_, cx| {
        let mut track = GpuiProgressTrack::new("pressing-step-track", theme, cx);
        track.show(shown, fill, FastValueArrival::Current, cx);
        track
    });
    track.update(cx, |track, cx| track.set_theme(theme, cx));
    track
}

impl Render for GpuiPickStep {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(step) = (self.step)(cx) else { return div() };
        let step = ProgressStep::catalog(step);
        let theme = self.theme.read(cx).theme();
        let label: SharedString = self.strings.read(cx).message(&step.message).into();
        let track = step_track(&label, step.fill, theme, window, cx);
        under_line(GpuiProgress::labelled(label, track, theme, cx).into_any_element())
    }
}
