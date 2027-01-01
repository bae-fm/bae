//! Why playback couldn't start or continue.

use super::BridgeCastReceiver;
use bae_bridge_shared::{
    bridge_error_category_key, BridgeErrorCategory, BridgeMessage, BridgeMessageArg,
    BridgeOriginalProblem,
};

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
    /// The computer with this name keeps the library and does not answer, and
    /// this device has no copy of the release. The line says "this device";
    /// the desktop apps say "this Mac" and "this computer" in words of their own.
    ComputerNotReached { computer: String },
    /// A local release's original files are gone or changed on this device.
    OriginalMissing,
    /// The computer with this name keeps the library and can't read the original
    /// that the audio of the track called `track` is in.
    OriginalUnavailable {
        track: String,
        computer: String,
        problem: bae_bridge_shared::BridgeOriginalProblem,
    },
    /// The audio output didn't start, for a reason of the device's or the
    /// speaker's.
    AudioOutput { problem: BridgeAudioOutputProblem },
    /// Any other failure: whose it is, and the opaque diagnostic detail.
    Diagnostic { failure: BridgePlaybackDiagnostic, detail: String },
}

/// What failed, of the failures that the person reads a category's line for.
/// Mirrors `bae_playback::PlaybackDiagnostic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaybackDiagnostic {
    /// A write found no space left on the disk.
    DiskFull,
    /// Storage couldn't be reached.
    Network,
    /// bae's own.
    Internal,
    /// The device playback was sent to refused a command while the link to it
    /// stayed up.
    Renderer,
}

/// The error category of a diagnostic playback failure, which words its line and
/// says what its detail shows and whether playing again can pass.
#[uniffi::export]
pub fn bridge_playback_diagnostic_category(
    failure: BridgePlaybackDiagnostic,
) -> BridgeErrorCategory {
    BridgeErrorCategory::from_core(failure.into_core().category())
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
/// release itself does. A diagnostic's line is its category's, and none of
/// those categories takes an argument. One source of these lines for every
/// platform.
#[uniffi::export]
pub fn bridge_playback_error_reason_line(reason: &BridgePlaybackErrorReason) -> BridgeMessage {
    let keyed = |key: &str| BridgeMessage { key: key.to_string(), args: Vec::new() };
    match reason {
        BridgePlaybackErrorReason::SyncDisconnected => {
            keyed("core.playback.error.sync_disconnected")
        }
        BridgePlaybackErrorReason::OnOtherDevice { device } => device.line(),
        BridgePlaybackErrorReason::ComputerNotReached { computer } => BridgeMessage {
            key: "core.playback.error.computer_not_reached".to_string(),
            args: vec![BridgeMessageArg::new("computer", computer.clone())],
        },
        BridgePlaybackErrorReason::OriginalMissing => keyed("core.release.original_missing"),
        BridgePlaybackErrorReason::OriginalUnavailable { track, computer, problem } => {
            BridgeMessage {
                key: match problem {
                    BridgeOriginalProblem::Missing => "core.playback.error.original_missing",
                    BridgeOriginalProblem::Changed => "core.playback.error.original_changed",
                    BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable => {
                        "core.playback.error.original_unreadable"
                    }
                }
                .to_string(),
                args: vec![
                    BridgeMessageArg::new("track", track.clone()),
                    BridgeMessageArg::new("computer", computer.clone()),
                ],
            }
        }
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
        BridgePlaybackErrorReason::Diagnostic { failure, .. } => {
            keyed(&bridge_error_category_key(bridge_playback_diagnostic_category(*failure)))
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
            PlaybackErrorReason::ComputerNotReached { computer } => {
                Self::ComputerNotReached { computer }
            }
            PlaybackErrorReason::OriginalMissing => Self::OriginalMissing,
            PlaybackErrorReason::OriginalUnavailable { track, computer, problem } => {
                let problem = BridgeOriginalProblem::from_core(problem);
                Self::OriginalUnavailable { track, computer, problem }
            }
            PlaybackErrorReason::AudioOutput { problem } => {
                Self::AudioOutput { problem: BridgeAudioOutputProblem::from_core(problem) }
            }
            PlaybackErrorReason::Diagnostic { failure, detail } => {
                Self::Diagnostic { failure: BridgePlaybackDiagnostic::from_core(failure), detail }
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

mirror_enum! {
    BridgePlaybackDiagnostic = bae_playback::PlaybackDiagnostic,
    from_core: fn,
    into_core: fn,
    variants: { DiskFull, Network, Internal, Renderer },
}
