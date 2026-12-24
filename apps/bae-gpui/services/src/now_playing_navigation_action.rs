//! The playing track's row in the library, on the release core says it is on, which the now
//! playing bar opens. The Mac's `NowPlayingNavigationAction`.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::report_bug, strings::Strings, BridgeError, BridgeListedTrack,
    BridgeNowPlayingDisplay, BugReporter,
};
use bae_gpui_bae_kit_services::{NowPlaying, PlaybackStore};
use gpui::{App, Entity, WindowId};

use crate::ui_store::{self, UiStore};

#[derive(Clone)]
pub struct NowPlayingNavigationAction {
    store: Entity<PlaybackStore>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    bugs: Arc<dyn BugReporter>,
}

impl NowPlayingNavigationAction {
    pub fn new(
        store: Entity<PlaybackStore>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        bugs: Arc<dyn BugReporter>,
    ) -> Self {
        Self { store, ui, strings, bugs }
    }

    /// Whether a track the library holds is loading, playing or paused.
    pub fn is_enabled(&self, cx: &App) -> bool {
        self.target(cx).is_some()
    }

    /// Show the playing track's row in the library. A state that names no track the library
    /// holds, which can arrive between the draw of the control and the press, is reported as a
    /// bug, and `window` says something went wrong.
    pub fn perform(&self, window: WindowId, cx: &mut App) {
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
        match state.current_track()?.display {
            BridgeNowPlayingDisplay::Library { track } => Some(track.clone()),
            BridgeNowPlayingDisplay::Removed => None,
        }
    }

    fn report_no_target(&self, window: WindowId, cx: &mut App) {
        let state = self.store.read(cx).now_playing().read(cx);
        let detail = format!("Go to Now Playing ran with no library track in {state:?}");
        report_bug(self.bugs.as_ref(), "NowPlayingNavigationAction.perform", &detail, &detail);
        let error = BridgeError::internal(&detail);
        ui_store::show_error(&self.ui, &self.strings, window, &error, None, cx);
    }
}
