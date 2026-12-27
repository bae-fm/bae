use super::*;
use crate::AudioError;
use crate::{AudioOutputProblem, PlaybackErrorReason};

fn kitchen() -> crate::renderer::CastReceiver {
    crate::renderer::CastReceiver {
        id: "58:55:CA:1A:2B:3C".to_string(),
        name: "Kitchen".to_string(),
        kind: crate::renderer::RendererKind::AirPlay,
        model: None,
        address: "192.168.1.9".to_string(),
        takes_volume: true,
    }
}

/// A device's or a speaker's problem reaches the person by name and is no
/// bug; bae's own failure is a bug and reads as one.
#[test]
fn an_audio_output_failure_names_its_reason() {
    for (error, problem) in [
        (AudioError::DeviceUnavailable, AudioOutputProblem::DeviceUnavailable),
        (
            AudioError::UnsupportedFormat { sample_rate: 352_800, channels: 2 },
            AudioOutputProblem::UnsupportedFormat,
        ),
        (
            AudioError::AirPlayRefused("connection refused".to_string()),
            AudioOutputProblem::AirPlayRefused,
        ),
        (
            AudioError::AirPlayPairingLost(kitchen()),
            AudioOutputProblem::AirPlayPairingLost { receiver: kitchen() },
        ),
    ] {
        let error = PlaybackError::AudioOutput(error);
        assert!(!error.is_bug(), "{error}");
        assert!(
            matches!(error.ui_reason(), PlaybackErrorReason::AudioOutput { problem: p } if p == problem),
            "{error}"
        );
    }

    let fault = crate::AudioFault::RaopKeyWrap("message too long".to_string());
    let error = PlaybackError::AudioOutput(AudioError::Unexpected(fault));
    assert!(error.is_bug());
    let PlaybackErrorReason::Diagnostic { failure, detail } = error.ui_reason() else {
        panic!("an unexpected failure is a diagnostic");
    };
    assert_eq!(failure, crate::PlaybackDiagnostic::Internal);
    assert!(detail.contains("RAOP key wrap"), "{detail}");
}

/// The person reads that there is no space left rather than that something
/// went wrong.
#[track_caller]
fn assert_says_the_disk_is_full(reason: PlaybackErrorReason) {
    let PlaybackErrorReason::Diagnostic { failure, .. } = reason else {
        panic!("a full disk is a diagnostic: {reason:?}");
    };
    assert_eq!(failure, crate::PlaybackDiagnostic::DiskFull);
}

#[test]
fn a_full_disk_in_a_library_write_stops_playback_with_its_own_reason() {
    let written = bae_store::DbError::Sqlite(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(13),
        None,
    ));
    let written = PlaybackError::from(written);
    assert!(!written.is_bug(), "{written}");
    assert_says_the_disk_is_full(written.ui_reason());
}

#[test]
fn a_full_disk_in_a_track_read_stops_playback_with_its_own_reason() {
    let read = bae_track_audio::TrackReadError::Io {
        context: "write the read cache".to_string(),
        source: std::io::Error::from_raw_os_error(bae_diagnostics::FULL_DISK_SYSTEM_ERROR),
    };
    assert_says_the_disk_is_full(read_failure_reason(&read));
}
