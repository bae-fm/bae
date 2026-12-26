//! The preview's seek bar.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::AppBug, line_clock::LineNow, strings::Strings, theme::GpuiWindowTheme,
};
use bae_gpui_bae_kit_services::{PlaybackStore, PreviewAudio};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiSeekBar, SeekBarKind};
use gpui::{AppContext, Context, Entity, IntoElement, Render, Window};

/// The seek bar over the store's preview line, so that a new line renders this view alone.
pub struct GpuiPreviewProgressView {
    bar: Entity<GpuiSeekBar>,
}

impl GpuiPreviewProgressView {
    pub fn new(
        store: &Entity<PlaybackStore>,
        audio: Arc<dyn PreviewAudio>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: LineNow,
        report_bug: Rc<dyn Fn(AppBug)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let bar = cx.new(|cx| {
            let seek = move |share, _: &mut gpui::App| audio.preview_seek_by_ratio(share);
            GpuiSeekBar::new(SeekBarKind::Preview, strings, theme, now, report_bug, seek, cx)
        });
        let line = store.read(cx).preview_line().clone();
        cx.observe(&line, |view, line, cx| {
            let line = line.read(cx).clone();
            view.bar.update(cx, |bar, cx| bar.show(line, cx));
        })
        .detach();
        let current = line.read(cx).clone();
        bar.update(cx, |bar, cx| bar.show(current, cx));
        Self { bar }
    }
}

impl Render for GpuiPreviewProgressView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.bar.clone()
    }
}
