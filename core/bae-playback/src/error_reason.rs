//! Why playback stopped, in the words the person is shown.

use bae_diagnostics::{ErrorFields, TypedError, UiErrorCategory};

/// Why playback couldn't start or continue. The cases where this device can't
/// reach the release's audio are user-actionable and keyed; every in-core
/// failure (decode, audio output, IO) is un-enumerable and routes to
/// `Diagnostic`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaybackErrorReason {
    /// A remote cloud-only track has no local copy and sync is disconnected —
    /// the user reconnects cloud sync to play it. Actionable, keyed.
    SyncDisconnected,
    /// A local release whose audio is on another device only, the one
    /// named, which hasn't uploaded it. Actionable, keyed.
    OnOtherDevice(bae_store::OtherDevice),
    /// The computer with this name keeps the library and does not answer, and
    /// this device has no copy of the audio. Actionable, keyed.
    ComputerNotReached { computer: String },
    /// A local release's original files are gone or changed on this device.
    /// Actionable, keyed.
    OriginalMissing,
    /// The computer with this name keeps the library and can't read the original
    /// that the audio of the track called `track` is in. Actionable, keyed.
    OriginalUnavailable { track: String, computer: String, problem: coven::OriginalProblem },
    /// The audio output didn't start, for a reason of the device's or the
    /// speaker's. Actionable, keyed.
    AudioOutput { problem: AudioOutputProblem },
    /// Any other failure: a full disk, storage out of reach, bae's own (decode,
    /// audio output, IO, DB, missing file) or a renderer refusing a command. The UI renders its
    /// generic per-category line plus `detail`, the opaque, log-only error
    /// chain.
    Diagnostic { failure: PlaybackDiagnostic, detail: String },
}

/// What failed, of the failures that the person reads a category's line for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackDiagnostic {
    /// A write found no space left on the disk.
    DiskFull,
    /// Storage couldn't be reached.
    Network,
    /// bae's own.
    Internal,
    /// The device playback was sent to refused a command while the link to
    /// it stayed up.
    Renderer,
}

/// What kept the audio output from starting, as the person can act on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioOutputProblem {
    /// The audio device was disconnected or is no longer available.
    DeviceUnavailable,
    /// The audio device can't play the track's sample rate and channels.
    UnsupportedFormat,
    /// The AirPlay speaker couldn't be reached or didn't accept the session.
    AirPlayRefused,
    /// The AirPlay speaker no longer knows this device: it forgot the pairing
    /// bae kept for it. Casting to `receiver` again pairs anew.
    AirPlayPairingLost { receiver: crate::renderer::CastReceiver },
}

impl PlaybackErrorReason {
    /// An internal-category diagnostic reason carrying the given opaque,
    /// log-only detail. For the in-core failure paths (decode, audio output,
    /// IO) that have no user-actionable distinction.
    pub fn internal(detail: impl std::fmt::Display) -> Self {
        Self::Diagnostic { failure: PlaybackDiagnostic::Internal, detail: detail.to_string() }
    }

    /// The diagnostic reason for `error`, with `detail` as its log-only text:
    /// a full disk when `error` or a cause of it is one, and bae's own failure
    /// otherwise.
    pub(crate) fn of_error<E: TypedError + ?Sized>(
        error: &E,
        detail: impl std::fmt::Display,
    ) -> Self {
        let failure = if ErrorFields::of(error).is_full_disk() {
            PlaybackDiagnostic::DiskFull
        } else {
            PlaybackDiagnostic::Internal
        };
        Self::Diagnostic { failure, detail: detail.to_string() }
    }

    /// Storage stayed out of reach; `detail` says for how long, untranslated.
    pub(crate) fn storage_unreachable(detail: impl std::fmt::Display) -> Self {
        Self::Diagnostic { failure: PlaybackDiagnostic::Network, detail: detail.to_string() }
    }

    /// A renderer refused a command; `detail` is why, untranslated.
    pub fn renderer(detail: impl std::fmt::Display) -> Self {
        Self::Diagnostic { failure: PlaybackDiagnostic::Renderer, detail: detail.to_string() }
    }
}

impl PlaybackDiagnostic {
    /// The error category the UI renders this failure's line from.
    pub fn category(self) -> UiErrorCategory {
        match self {
            Self::DiskFull => UiErrorCategory::DiskFull,
            Self::Network => UiErrorCategory::Network,
            Self::Internal => UiErrorCategory::Internal,
            Self::Renderer => UiErrorCategory::Renderer,
        }
    }
}
