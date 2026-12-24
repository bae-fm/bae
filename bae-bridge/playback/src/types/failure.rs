//! Why playback couldn't start or continue.

use super::BridgeCastReceiver;
use bae_bridge_shared::{bridge_error_category_key, BridgeErrorCategory, BridgeMessage};

/// Why playback couldn't start or continue. Each failure has a line
/// (`bridge_playback_error_reason_line`). The cases where this device can't reach
/// the audio are user-actionable and keyed; every in-core failure is
/// un-enumerable and rides in `Diagnostic`, which an app shows as it shows any
/// diagnostic: the category's line, with the detail to copy.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaybackErrorReason {
    /// A remote cloud-only track isn't downloaded and sync is disconnected —
    /// the user reconnects to play it.
    SyncDisconnected,
    /// A local release whose audio is on another device only, the one named,
    /// which hasn't uploaded it.
    OnOtherDevice { device: bae_bridge_shared::BridgeOtherDevice },
    /// A local release's original files are gone or changed on this device.
    OriginalMissing,
    /// The audio output didn't start, for a reason of the device's or the
    /// speaker's.
    AudioOutput { problem: BridgeAudioOutputProblem },
    /// Any other failure: its error category, and the opaque diagnostic detail.
    Diagnostic { category: BridgeErrorCategory, detail: String },
}

/// What kept the audio output from starting. Mirrors
/// `bae_playback::AudioOutputProblem`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAudioOutputProblem {
    /// The audio device was disconnected or is no longer available.
    DeviceUnavailable,
    /// The audio device can't play the track's sample rate and channels.
    UnsupportedFormat,
    /// The AirPlay speaker couldn't be reached or didn't accept the session.
    AirPlayRefused,
    /// The AirPlay speaker no longer knows this device. `receiver` is the
    /// speaker a cast to it again goes to (Pair again…).
    AirPlayPairingLost { receiver: BridgeCastReceiver },
}

/// The line of a playback failure. A release on another device names it, as the
/// release itself does. A diagnostic's line is its category's: an app words it as
/// it words any category, which formats the arguments that some categories take.
/// One source of these lines for every platform.
#[uniffi::export]
pub fn bridge_playback_error_reason_line(reason: &BridgePlaybackErrorReason) -> BridgeMessage {
    let keyed = |key: &str| BridgeMessage { key: key.to_string(), args: Vec::new() };
    match reason {
        BridgePlaybackErrorReason::SyncDisconnected => {
            keyed("core.playback.error.sync_disconnected")
        }
        BridgePlaybackErrorReason::OnOtherDevice { device } => device.line(),
        BridgePlaybackErrorReason::OriginalMissing => keyed("core.release.original_missing"),
        BridgePlaybackErrorReason::AudioOutput { problem } => keyed(match problem {
            BridgeAudioOutputProblem::DeviceUnavailable => {
                "core.playback.error.audio_device_unavailable"
            }
            BridgeAudioOutputProblem::UnsupportedFormat => {
                "core.playback.error.audio_format_unsupported"
            }
            BridgeAudioOutputProblem::AirPlayRefused => "core.playback.error.airplay_refused",
            BridgeAudioOutputProblem::AirPlayPairingLost { .. } => {
                "core.playback.error.airplay_pairing_lost"
            }
        }),
        BridgePlaybackErrorReason::Diagnostic { category, .. } => {
            keyed(&bridge_error_category_key(category.clone()))
        }
    }
}

impl BridgePlaybackErrorReason {
    pub(crate) fn from_core(reason: bae_playback::PlaybackErrorReason) -> Self {
        use bae_playback::PlaybackErrorReason;
        match reason {
            PlaybackErrorReason::SyncDisconnected => Self::SyncDisconnected,
            PlaybackErrorReason::OnOtherDevice(device) => Self::OnOtherDevice {
                device: bae_bridge_shared::BridgeOtherDevice::from_core(device),
            },
            PlaybackErrorReason::OriginalMissing => Self::OriginalMissing,
            PlaybackErrorReason::AudioOutput { problem } => {
                Self::AudioOutput { problem: BridgeAudioOutputProblem::from_core(problem) }
            }
            PlaybackErrorReason::Diagnostic { failure, detail } => Self::Diagnostic {
                category: BridgeErrorCategory::from_core(failure.category()),
                detail,
            },
        }
    }
}

mirror_enum! {
    BridgeAudioOutputProblem = bae_playback::AudioOutputProblem,
    from_core: fn,
    variants: {
        DeviceUnavailable,
        UnsupportedFormat,
        AirPlayRefused,
        AirPlayPairingLost { receiver: (BridgeCastReceiver) },
    },
}
