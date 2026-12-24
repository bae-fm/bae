//! The playing track's row in the library, on the release core says it is on, which the now
//! playing bar opens. The Mac's `NowPlayingNavigationAction`.

use bae_gpui_bae_kit::{BridgeListedTrack, BridgeNowPlayingDisplay};
use bae_gpui_bae_kit_services::{NowPlaying, PlaybackStore};
use gpui::{App, Entity};

use crate::ui_store::UiStore;

#[derive(Clone)]
pub struct NowPlayingNavigationAction {
    store: Entity<PlaybackStore>,
    ui: Entity<UiStore>,
}

impl NowPlayingNavigationAction {
    pub fn new(store: Entity<PlaybackStore>, ui: Entity<UiStore>) -> Self {
        Self { store, ui }
    }

    /// Show the playing track's row in the library. A removed track still
    /// plays and has no row, so nothing happens.
    pub fn perform(&self, cx: &mut App) {
        let Some(track) = self.target(cx) else {
            tracing::debug!("Go to Now Playing found no playing track that the library holds");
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
}
