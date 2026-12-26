//! The playing track's seek bar.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    diagnostics::AppBug, line_clock::LineNow, strings::Strings, theme::GpuiWindowTheme,
    BridgeConfig,
};
use bae_gpui_bae_kit_services::{NowPlaying, PlaybackStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiSeekBar, SeekBarKind};
use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Window};

/// The seek bar over the store's track line, so that a new line renders this view alone.
pub struct GpuiPlaybackProgress {
    store: Entity<PlaybackStore>,
    bar: Entity<GpuiSeekBar>,
    /// The track whose held parts the bar follows.
    held_track: Option<String>,
}

impl GpuiPlaybackProgress {
    pub fn new(
        store: &Entity<PlaybackStore>,
        config: &Entity<BridgeConfig>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: LineNow,
        report_bug: Rc<dyn Fn(AppBug)>,
        on_seek: impl Fn(f64, &mut App) + 'static,
        on_show_remaining_time: impl Fn(bool, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let kind =
            SeekBarKind::PlayingTrack { on_show_remaining_time: Box::new(on_show_remaining_time) };
        let bar = cx.new(|cx| GpuiSeekBar::new(kind, strings, theme, now, report_bug, on_seek, cx));
        let playing = store.read(cx);
        let line = playing.track_line().clone();
        let now_playing = playing.now_playing().clone();
        cx.observe(&line, |view, line, cx| {
            let line = line.read(cx).clone();
            view.bar.update(cx, |bar, cx| bar.show(line, cx));
        })
        .detach();
        cx.observe(&now_playing, |view, _, cx| view.follow_held_parts(cx)).detach();
        cx.observe(config, |view, config, cx| {
            let show = config.read(cx).show_remaining_time;
            view.bar.update(cx, |bar, cx| bar.set_show_remaining_time(show, cx));
        })
        .detach();
        let show = config.read(cx).show_remaining_time;
        let current = line.read(cx).clone();
        bar.update(cx, |bar, cx| {
            bar.set_show_remaining_time(show, cx);
            bar.show(current, cx);
        });
        let mut view = Self { store: store.clone(), bar, held_track: None };
        view.follow_held_parts(cx);
        view
    }

    /// Follow the held parts of the playing track, once another track plays.
    fn follow_held_parts(&mut self, cx: &mut Context<Self>) {
        let store = self.store.read(cx);
        let track = store.now_playing().read(cx).current_track().map(|track| track.id);
        if self.held_track.as_deref() == track {
            return;
        }
        let source = store.track_buffered(track);
        self.held_track = track.map(str::to_owned);
        self.bar.update(cx, |bar, cx| bar.hold(source, cx));
    }
}

impl Render for GpuiPlaybackProgress {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.bar.clone()
    }
}
