//! Why playback couldn't start or continue.

use super::BridgeCastReceiver;
use bae_bridge_shared::{BridgeError, BridgeMessage};

/// Why playback couldn't start or continue. The cases where this device can't
/// reach the audio are user-actionable and have a line (`bridge_playback_error_reason_line`);
/// every in-core failure is un-enumerable and rides in `Diagnostic` — the UI
/// renders it through the same `BridgeError` path (generic per-category line +
/// copyable diagnostic detail).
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
    /// Any other failure. Carries the underlying `BridgeError`; the UI renders
    /// its generic per-category line plus the opaque diagnostic detail.
    Diagnostic { error: BridgeError },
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

/// The line for the actionable `BridgePlaybackErrorReason` variants, or
/// `None` for `Diagnostic` (which the UI renders through the `BridgeError`
/// category path instead). A release on another device names it, as the
/// release itself does. One source of these lines for every platform.
#[uniffi::export]
pub fn bridge_playback_error_reason_line(
    reason: &BridgePlaybackErrorReason,
) -> Option<BridgeMessage> {
    let keyed = |key: &str| Some(BridgeMessage { key: key.to_string(), args: Vec::new() });
    match reason {
        BridgePlaybackErrorReason::SyncDisconnected => {
            keyed("core.playback.error.sync_disconnected")
        }
        BridgePlaybackErrorReason::OnOtherDevice { device } => Some(device.line()),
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
        BridgePlaybackErrorReason::Diagnostic { .. } => None,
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
            PlaybackErrorReason::Diagnostic { failure, detail } => {
                Self::Diagnostic { error: BridgeError::categorized(failure.category(), detail) }
            }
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
