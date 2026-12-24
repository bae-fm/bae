//! The playing track's row in the library, on the release core says it is on, which the now
//! playing bar and the queue's card open. The Mac's `NowPlayingNavigationAction`.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, strings::Strings, text, BridgeListedTrack, LibraryTrack,
};
use bae_gpui_bae_kit_services::{NowPlaying, PlaybackStore};
use gpui::{App, Entity, Window};

use crate::ui_store::UiStore;

#[derive(Clone)]
pub struct NowPlayingNavigationAction {
    store: Entity<PlaybackStore>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    report_bug: Rc<dyn Fn(&str)>,
}

impl NowPlayingNavigationAction {
    pub fn new(
        store: Entity<PlaybackStore>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        report_bug: Rc<dyn Fn(&str)>,
    ) -> Self {
        Self { store, ui, strings, report_bug }
    }

    /// Whether a track plays or is paused and the library holds it. A removed track still plays
    /// and has no row.
    pub fn is_enabled(&self, cx: &App) -> bool {
        self.target(cx).is_some()
    }

    /// Show the playing track's row in the library.
    pub fn perform(&self, window: &mut Window, cx: &mut App) {
        let Some(track) = self.target(cx) else {
            self.report_no_target(window, cx);
            return;
        };
        self.ui.update(cx, |ui, cx| {
            ui.navigate_to_album(
                track.display.album_id,
                Some(track.track_id),
                Some(track.display.release_id),
                cx,
            )
        });
    }

    /// The playing track, while the library holds it.
    fn target(&self, cx: &App) -> Option<BridgeListedTrack> {
        let state = self.store.read(cx).now_playing().read(cx);
        state.current_track()?.display.library_track().cloned()
    }

    /// The state names no track in the library: core's value that removed the track or stopped
    /// playback can arrive after the view drew the action enabled and before the person chose it.
    fn report_no_target(&self, window: &mut Window, cx: &mut App) {
        (self.report_bug)("Go to Now Playing ran with no library track");
        let line = text!(self.strings.read(cx), Core, "core.error.category.internal").into_owned();
        let window = window.window_handle().window_id();
        self.ui.update(cx, |ui, cx| ui.show_error(window, DisplayError::new(line), None, cx));
    }
}
