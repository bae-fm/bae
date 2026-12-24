use std::{future::Future, sync::Arc};

use bae_bridge_playback::{AirPlayCodePromptCallback, BridgeBrowsingFor, BridgePlayback};
use bae_gpui_bae_kit::{BridgeCastTranscodeFormat, BridgeError};

/// What turning the Play on other devices switch does.
#[derive(Debug, PartialEq, Eq)]
pub enum CastToggleAction<'a> {
    /// Write the setting.
    Apply(bool),
    /// Turning it off would end playback on this receiver: ask first.
    ConfirmDisconnect(&'a str),
}

/// What turning the switch to `enabled` does while playback is on the receiver
/// `casting_device_name`, if it is on one.
pub fn cast_toggle_action(
    enabled: bool,
    casting_device_name: Option<&str>,
) -> CastToggleAction<'_> {
    match casting_device_name {
        Some(receiver) if !enabled => CastToggleAction::ConfirmDisconnect(receiver),
        _ => CastToggleAction::Apply(enabled),
    }
}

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
