use super::super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSortField {
    Title,
    Artist,
    Year,
    DateAdded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSortCriterion {
    pub field: BridgeSortField,
    pub direction: BridgeSortDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveBitDepth {
    SameAsSource,
    Bits16,
}

/// A value a file name pattern fills in from the track being saved. Mirror of
/// bae-preferences' `SaveFilenameValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFilenameValue {
    Title,
    Artist,
    Album,
    /// The year the album first came out.
    AlbumYear,
    /// The year this release came out, else the album's.
    ReleaseYear,
    TrackNumber,
    DiscNumber,
    TrackTotal,
}

/// A value the folder name pattern of a release save fills in from the
/// release. Mirror of bae-preferences' `SaveFolderValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFolderValue {
    Artist,
    Album,
    /// The year the album first came out.
    AlbumYear,
    /// The year this release came out, else the album's.
    ReleaseYear,
    Label,
    CatalogNumber,
}

/// One piece of the file name pattern: a value the save fills in, or text the
/// person typed, kept as typed. Mirror of bae-preferences' `NamePiece`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFilenamePiece {
    Value { value: BridgeSaveFilenameValue },
    Text { text: String },
}

/// One piece of the folder name pattern, like [`BridgeSaveFilenamePiece`].
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFolderPiece {
    Value { value: BridgeSaveFolderValue },
    Text { text: String },
}

/// Why a name pattern can't make a name, as core's validation answers.
/// Mirror of bae-preferences' `NamePatternError`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeNamePatternError {
    /// The pattern has no pieces.
    Empty,
    /// The first piece is typed text starting with ".".
    StartsWithDot,
    /// Typed text holds this character, which a name can't have.
    ForbiddenCharacter { character: String },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveCodec {
    Flac { bit_depth: BridgeSaveBitDepth },
    Mp3 { bitrate_kbps: u32 },
    Aac { bitrate_kbps: u32 },
    OpusOgg { bitrate_kbps: u32 },
    Wav { bit_depth: BridgeSaveBitDepth },
    Aiff { bit_depth: BridgeSaveBitDepth },
}

/// Why playback couldn't start or continue. The cases where this device can't
/// reach the audio are user-actionable and have a line (`bridge_playback_error_reason_line`);
/// every in-core failure is un-enumerable and rides in `Diagnostic` — the UI
/// renders it through the same `BridgeError` path (generic per-category line +
/// copyable diagnostic detail).
#[derive(Debug, Clone, uniffi::Enum)]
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

/// A watch of an outside answer ends as its library read does, or with the
/// bug its asks panicked with, which their task has reported.
impl From<crate::AnswerWatchError> for BridgeError {
    fn from(error: crate::AnswerWatchError) -> Self {
        match error {
            crate::AnswerWatchError::Read(error) => error.into(),
            crate::AnswerWatchError::AskPanicked(bug) => {
                Self::unfinished(bae_util::task_failure::TaskFailed::Panicked(bug))
            }
        }
    }
}

/// A metadata source's switch failed on its preference or on the searches it
/// closes, each crossing as that error does.
impl From<crate::MetadataSourceSwitchError> for BridgeError {
    fn from(error: crate::MetadataSourceSwitchError) -> Self {
        match error {
            crate::MetadataSourceSwitchError::Preference(error) => error.into(),
            crate::MetadataSourceSwitchError::Searches(error) => error.into(),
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
            PlaybackErrorReason::Diagnostic { failure, detail } => {
                Self::Diagnostic { error: BridgeError::categorized(failure.category(), detail) }
            }
        }
    }
}

impl BridgeAudioOutputProblem {
    pub(crate) fn from_core(problem: bae_playback::AudioOutputProblem) -> Self {
        use bae_playback::AudioOutputProblem;
        match problem {
            AudioOutputProblem::DeviceUnavailable => Self::DeviceUnavailable,
            AudioOutputProblem::UnsupportedFormat => Self::UnsupportedFormat,
            AudioOutputProblem::AirPlayRefused => Self::AirPlayRefused,
            AudioOutputProblem::AirPlayPairingLost { receiver } => {
                Self::AirPlayPairingLost { receiver: BridgeCastReceiver::from_core(receiver) }
            }
        }
    }
}

#[cfg(all(test, desktop))]
#[path = "settings_tests.rs"]
mod tests;
