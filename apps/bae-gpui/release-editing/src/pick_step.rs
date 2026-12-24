//! The line under a picked row that names the step core's read of the release is at.

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeCatalogApplyStep};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiProgressContainer, ProgressLook, ProgressStep};
use gpui::{div, AppContext, Context, Entity, IntoElement, Render, Window};

use crate::pressing_row::under_line;

/// Shows the step as it changes, so a new step renders none of the rows' data again.
pub struct GpuiPickStep {
    progress: Entity<GpuiProgressContainer>,
    /// Whether a step runs, which the line under the row takes room for.
    shown: bool,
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
        let progress = cx.new(|cx| {
            let idle = |_: &Strings, _: &gpui::App| div().into_any_element();
            GpuiProgressContainer::new(strings, theme, ProgressLook::Line, idle, cx)
        });
        let mut view = Self { progress, shown: false };
        view.show(step(source.read(cx)), cx);
        cx.observe(source, move |view, source, cx| view.show(step(source.read(cx)), cx)).detach();
        view
    }

    fn show(&mut self, step: Option<BridgeCatalogApplyStep>, cx: &mut Context<Self>) {
        let shown = step.is_some();
        self.progress.update(cx, |progress, cx| {
            progress.show(step.map(ProgressStep::catalog), FastValueArrival::Current, cx)
        });
        if shown != self.shown {
            self.shown = shown;
            cx.notify();
        }
    }
}

impl Render for GpuiPickStep {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        if !self.shown {
            return div();
        }
        under_line(self.progress.clone().into_any_element())
    }
}
