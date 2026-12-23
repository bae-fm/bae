use bae_bridge_playback::BridgePlayback;
use bae_bridge_shared::BridgePreviewTarget;
use bae_gpui_bae_kit::BridgeError;

/// The playback of a candidate's audio files in the import inspector, apart from the library's
/// now-playing track.
pub trait PreviewAudio: Send + Sync + 'static {
    fn preview_play(&self, target: BridgePreviewTarget) -> Result<(), BridgeError>;
    fn preview_stop(&self);
    /// Pause the preview (`true`) or play it on (`false`); one already so stays so.
    fn preview_set_paused(&self, paused: bool);
    fn preview_seek_by_ratio(&self, ratio: f64);
}

impl PreviewAudio for BridgePlayback {
    fn preview_play(&self, target: BridgePreviewTarget) -> Result<(), BridgeError> {
        BridgePlayback::preview_play(self, target)
    }

    fn preview_stop(&self) {
        BridgePlayback::preview_stop(self);
    }

    fn preview_set_paused(&self, paused: bool) {
        BridgePlayback::preview_set_paused(self, paused);
    }

    fn preview_seek_by_ratio(&self, ratio: f64) {
        BridgePlayback::preview_seek_by_ratio(self, ratio);
    }
}
