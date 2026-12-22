use std::future::Future;

use bae_bridge_playback::{AirPlayCodePromptCallback, BridgeBrowsingFor};
use bae_gpui_bae_kit::{AppHandle, BridgeCastTranscodeFormat, BridgeError};

use super::Library;

impl Library<AppHandle> {
    pub fn cast_to(
        &self,
        receiver: String,
        prompt: Box<dyn AirPlayCodePromptCallback>,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.handle.playback().cast_to(receiver, prompt)
    }

    pub fn stop_casting(&self) {
        self.handle.playback().stop_casting();
    }

    pub fn start_cast_discovery(&self, asker: BridgeBrowsingFor) {
        self.handle.playback().start_cast_discovery(asker);
    }

    pub fn stop_cast_discovery(&self, asker: BridgeBrowsingFor) {
        self.handle.playback().stop_cast_discovery(asker);
    }

    pub fn set_cast_enabled(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.handle.playback().set_cast_enabled(enabled)
    }

    pub fn set_cast_transcode_format(
        &self,
        format: BridgeCastTranscodeFormat,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.handle.playback().set_cast_transcode_format(format)
    }
}
