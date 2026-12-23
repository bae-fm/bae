use std::{future::Future, sync::Arc};

use bae_bridge_playback::{AirPlayCodePromptCallback, BridgeBrowsingFor, BridgePlayback};
use bae_gpui_bae_kit::{BridgeCastTranscodeFormat, BridgeError};

/// Device discovery, and switching playback to or from a device. Reads flow through the
/// [`CastStore`](crate::CastStore).
pub trait Cast: Send + Sync + 'static {
    /// Browse for devices for `asker`, the place that opened.
    fn start_discovery(&self, asker: BridgeBrowsingFor);
    /// `asker` closed. Browsing ends with the last place open.
    fn stop_discovery(&self, asker: BridgeBrowsingFor);
    /// Switch playback to the device with this id, asking `prompt` for the code an AirPlay
    /// receiver wants.
    fn cast_to(
        self: Arc<Self>,
        device_id: String,
        prompt: Box<dyn AirPlayCodePromptCallback>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Stop playing on the receiver and return playback to local output.
    fn stop_casting(&self);
    /// Whether playing on other devices is available at all. Turning it off stops discovery and
    /// ends a session in flight.
    fn set_enabled(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// What a track a device can't play directly is converted to. Core reads it as each track is
    /// loaded onto a device.
    fn set_transcode_format(
        self: Arc<Self>,
        format: BridgeCastTranscodeFormat,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

impl Cast for BridgePlayback {
    fn start_discovery(&self, asker: BridgeBrowsingFor) {
        self.start_cast_discovery(asker);
    }

    fn stop_discovery(&self, asker: BridgeBrowsingFor) {
        self.stop_cast_discovery(asker);
    }

    fn cast_to(
        self: Arc<Self>,
        device_id: String,
        prompt: Box<dyn AirPlayCodePromptCallback>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        BridgePlayback::cast_to(self, device_id, prompt)
    }

    fn stop_casting(&self) {
        BridgePlayback::stop_casting(self);
    }

    fn set_enabled(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.set_cast_enabled(enabled)
    }

    fn set_transcode_format(
        self: Arc<Self>,
        format: BridgeCastTranscodeFormat,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.set_cast_transcode_format(format)
    }
}
