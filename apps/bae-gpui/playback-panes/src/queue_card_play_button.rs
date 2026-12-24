//! Play or Pause on the queue's card of the playing track.

use bae_gpui_bae_kit::theme::{GpuiThemeIcon, ThemeSize};
use bae_gpui_bae_kit_services::{LibraryCalls, LibrarySessionHandle, NowPlaying, PlaybackStore};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, PlayPauseControl, PlayPauseLook};
use bae_gpui_library_kit::ListedTrackActions;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{Context, Entity, FocusHandle, IntoElement, Render, Window};

pub(crate) struct QueueCardPlayButton<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> {
    actions: ListedTrackActions<H, C, E>,
    /// Whether the button shows Pause.
    is_playing: bool,
    focus: FocusHandle,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave>
    QueueCardPlayButton<H, C, E>
{
    pub(crate) fn new(
        store: &Entity<PlaybackStore>,
        actions: ListedTrackActions<H, C, E>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        let playing = store.read(cx).now_playing().clone();
        cx.observe(&playing, |button, playing, cx| {
            let is_playing = playing.read(cx).is_playing();
            if button.is_playing != is_playing {
                button.is_playing = is_playing;
                cx.notify();
            }
        })
        .detach();
        Self { is_playing: playing.read(cx).is_playing(), actions, focus: cx.focus_handle() }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave> Render
    for QueueCardPlayButton<H, C, E>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let actions = self.actions.clone();
        PlayPauseControl {
            focus: &self.focus,
            is_playing: self.is_playing,
            icon_size: GpuiThemeIcon::MEDIUM,
            side: ThemeSize::HIT_TARGET,
            look: PlayPauseLook::Card,
            theme: self.actions.theme().read(cx).theme(),
        }
        .element(
            self.actions.strings().read(cx),
            move |playing, _, _| if playing { actions.resume() } else { actions.pause() },
            cx,
        )
    }
}
