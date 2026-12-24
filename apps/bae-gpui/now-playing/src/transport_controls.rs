//! The transport over the store, which renders only when something it shows changes.

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeRepeatMode};
use bae_gpui_bae_kit_services::{NowPlaying, PlaybackStore};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_playback_panes::SetShuffle;
use gpui::{div, App, Context, Entity, IntoElement, ParentElement, Render, Styled, Window};

use crate::transport::{GpuiTransport, SetPlaying, SetRepeatMode};

/// What the transport's buttons ask of playback.
#[derive(Clone)]
pub(crate) struct TransportActions {
    pub on_set_playing: SetPlaying,
    pub on_next: WindowAction,
    pub on_previous: WindowAction,
    pub on_set_shuffle: SetShuffle,
    pub on_set_repeat_mode: SetRepeatMode,
}

/// What the transport shows of playback.
#[derive(PartialEq)]
struct Shown {
    is_playing: bool,
    waits_on_storage: bool,
    shuffled: bool,
    repeat_mode: Option<BridgeRepeatMode>,
}

impl Shown {
    fn read(store: &Entity<PlaybackStore>, cx: &App) -> Self {
        let store = store.read(cx);
        let now_playing = store.now_playing().read(cx);
        Self {
            is_playing: now_playing.is_playing(),
            waits_on_storage: now_playing.waits_for_audio(),
            shuffled: store.shuffled(cx),
            repeat_mode: store.settings(cx).map(|settings| settings.repeat_mode),
        }
    }
}

pub(crate) struct TransportControls {
    store: Entity<PlaybackStore>,
    shown: Shown,
    actions: TransportActions,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl TransportControls {
    pub(crate) fn new(
        store: Entity<PlaybackStore>,
        actions: TransportActions,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The store says when core first says the repeat mode, the rest say each change.
        cx.observe(&store, |view, _, cx| view.follow(cx)).detach();
        let playing = store.read(cx);
        let (now_playing, queue_status) =
            (playing.now_playing().clone(), playing.queue_status().clone());
        cx.observe(&now_playing, |view, _, cx| view.follow(cx)).detach();
        cx.observe(&queue_status, |view, _, cx| view.follow(cx)).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let shown = Shown::read(&store, cx);
        Self { store, shown, actions, theme, strings }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let shown = Shown::read(&self.store, cx);
        if self.shown != shown {
            self.shown = shown;
            cx.notify();
        }
    }
}

impl Render for TransportControls {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let actions = self.actions.clone();
        div().size_full().flex().justify_center().child(GpuiTransport {
            is_playing: self.shown.is_playing,
            waits_on_storage: self.shown.waits_on_storage,
            shuffled: self.shown.shuffled,
            repeat_mode: self.shown.repeat_mode.clone(),
            on_set_playing: actions.on_set_playing,
            on_next: actions.on_next,
            on_previous: actions.on_previous,
            on_set_shuffle: actions.on_set_shuffle,
            on_set_repeat_mode: actions.on_set_repeat_mode,
            theme: self.theme.read(cx).theme(),
            strings: self.strings.clone(),
        })
    }
}
