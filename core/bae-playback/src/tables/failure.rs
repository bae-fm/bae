//! The device's `playback_failure` row: why playback last failed, until it
//! next plays or the person dismisses the failure notice. Its table is
//! `failure.sql`.

use super::now::{required, unknown, ReceiverColumns, ReceiverValues, StoredReceiver};
use super::*;
use crate::renderer::CastReceiver;
use crate::{AudioOutputProblem, PlaybackDiagnostic, PlaybackErrorReason};
use rusqlite::types::Value;

/// The `playback_failure` table.
const TABLE: &str = "playback_failure";

// The playback failure that stands, if one does.
coven::fragment!(
    PlaybackFailure complete {
        failure_device_state: Option<coven::DeviceState>,
        failure_receiver_kind: Option<crate::renderer::RendererKind>,
        failure_receiver_takes_volume: Option<bool>,
    },
    r#"
    SELECT failed.failure, failed.failure_problem, failed.failure_detail, failed.failure_device,
           failed.failure_device_state, failed.failure_track, failed.failure_receiver_id, failed.failure_receiver_name,
           failed.failure_receiver_kind, failed.failure_receiver_model,
           failed.failure_receiver_address, failed.failure_receiver_takes_volume
    FROM playback_failure AS failed
"#
);

/// Put `reason` as why playback last failed, over an earlier failure.
pub(super) async fn put_failure(
    store: &Store,
    reason: &PlaybackErrorReason,
) -> Result<(), DbError> {
    let row = failure_row(reason);
    store
        .change_host_tables(move |rows| {
            rows.put(TABLE, row);
        })
        .await
}

/// Delete the failure's row in an edit of the host tables, if there is one.
pub(super) fn delete_failure_row(rows: &mut coven::HostTableRows<'_, '_>) {
    rows.delete(TABLE, &[SINGLETON]);
}

/// The person dismissed the failure notice: delete the failure, so the notice
/// shows again only for a later one.
pub async fn dismiss_playback_failure(store: &Store) -> Result<(), DbError> {
    store.change_host_tables(delete_failure_row).await
}

/// A failure as the failure's columns hold it.
struct FailureColumns<'a> {
    failure: &'static str,
    problem: Option<&'static str>,
    detail: Option<&'a str>,
    device: Option<&'a str>,
    device_state: Option<coven::DeviceState>,
    track: Option<&'a str>,
    receiver: Option<&'a CastReceiver>,
}

/// The receiver that no longer accepts this device.
const FAILURE_RECEIVER: ReceiverColumns = ReceiverColumns {
    id: "playback_failure.failure_receiver_id",
    name: "playback_failure.failure_receiver_name",
    kind: "playback_failure.failure_receiver_kind",
    address: "playback_failure.failure_receiver_address",
    takes_volume: "playback_failure.failure_receiver_takes_volume",
};

impl<'a> FailureColumns<'a> {
    fn of(reason: &'a PlaybackErrorReason) -> Self {
        let columns = |failure| Self {
            failure,
            problem: None,
            detail: None,
            device: None,
            device_state: None,
            track: None,
            receiver: None,
        };
        match reason {
            PlaybackErrorReason::SyncDisconnected => columns("sync_disconnected"),
            PlaybackErrorReason::OnOtherDevice(device) => Self {
                device: Some(device.name()),
                device_state: Some(device.state()),
                ..columns("on_other_device")
            },
            PlaybackErrorReason::ComputerNotReached { computer } => {
                Self { device: Some(computer), ..columns("computer_not_reached") }
            }
            PlaybackErrorReason::OriginalMissing => columns("original_missing"),
            PlaybackErrorReason::OriginalUnavailable { track, computer, problem } => Self {
                problem: Some(bae_store::original_problem::name(*problem)),
                device: Some(computer),
                track: Some(track),
                ..columns("original_unavailable")
            },
            PlaybackErrorReason::AudioOutput { problem } => Self {
                problem: Some(match problem {
                    AudioOutputProblem::DeviceUnavailable => "device_unavailable",
                    AudioOutputProblem::UnsupportedFormat => "unsupported_format",
                    AudioOutputProblem::AirPlayRefused => "airplay_refused",
                    AudioOutputProblem::AirPlayPairingLost { .. } => "airplay_pairing_lost",
                }),
                receiver: match problem {
                    AudioOutputProblem::AirPlayPairingLost { receiver } => Some(receiver),
                    AudioOutputProblem::DeviceUnavailable
                    | AudioOutputProblem::UnsupportedFormat
                    | AudioOutputProblem::AirPlayRefused => None,
                },
                ..columns("audio_output")
            },
            PlaybackErrorReason::Diagnostic { failure, detail } => Self {
                detail: Some(detail),
                ..columns(match failure {
                    PlaybackDiagnostic::DiskFull => "disk_full",
                    PlaybackDiagnostic::Network => "network",
                    PlaybackDiagnostic::Internal => "internal",
                    PlaybackDiagnostic::Renderer => "renderer",
                })
            },
        }
    }
}

/// The row that says playback failed for `reason`, in the order the table
/// declares its columns.
pub(super) fn failure_row(reason: &PlaybackErrorReason) -> Vec<Value> {
    let columns = FailureColumns::of(reason);
    let text = |value: Option<&str>| Value::from(value.map(str::to_owned));
    let mut row = vec![
        SINGLETON,
        columns.failure.to_owned().into(),
        text(columns.problem),
        text(columns.detail),
        text(columns.device),
        text(columns.device_state.map(coven::DeviceState::name)),
        text(columns.track),
    ];
    row.extend(ReceiverValues::of(columns.receiver).into_columns());
    row
}

impl PlaybackFailure {
    /// Why playback last failed.
    pub fn reason(self) -> Result<PlaybackErrorReason, DbError> {
        let diagnostic = |failure| -> Result<PlaybackErrorReason, DbError> {
            let detail = required(self.failure_detail.clone(), "playback_failure.failure_detail")?;
            Ok(PlaybackErrorReason::Diagnostic { failure, detail })
        };
        Ok(match self.failure.as_str() {
            "sync_disconnected" => PlaybackErrorReason::SyncDisconnected,
            "on_other_device" => PlaybackErrorReason::OnOtherDevice(bae_store::OtherDevice::of(
                required(self.failure_device.clone(), "playback_failure.failure_device")?,
                required(self.failure_device_state, "playback_failure.failure_device_state")?,
            )),
            "computer_not_reached" => PlaybackErrorReason::ComputerNotReached {
                computer: required(self.failure_device.clone(), "playback_failure.failure_device")?,
            },
            "original_missing" => PlaybackErrorReason::OriginalMissing,
            "original_unavailable" => PlaybackErrorReason::OriginalUnavailable {
                track: required(self.failure_track.clone(), "playback_failure.failure_track")?,
                computer: required(self.failure_device.clone(), "playback_failure.failure_device")?,
                problem: bae_store::original_problem::named(
                    "playback_failure.failure_problem",
                    &required(self.failure_problem.clone(), "playback_failure.failure_problem")?,
                )?,
            },
            "audio_output" => {
                let problem =
                    required(self.failure_problem.as_deref(), "playback_failure.failure_problem")?;
                PlaybackErrorReason::AudioOutput {
                    problem: match problem {
                        "device_unavailable" => AudioOutputProblem::DeviceUnavailable,
                        "unsupported_format" => AudioOutputProblem::UnsupportedFormat,
                        "airplay_refused" => AudioOutputProblem::AirPlayRefused,
                        "airplay_pairing_lost" => AudioOutputProblem::AirPlayPairingLost {
                            receiver: StoredReceiver {
                                id: self.failure_receiver_id.clone(),
                                name: self.failure_receiver_name.clone(),
                                kind: self.failure_receiver_kind,
                                model: self.failure_receiver_model.clone(),
                                address: self.failure_receiver_address.clone(),
                                takes_volume: self.failure_receiver_takes_volume,
                            }
                            .read(&FAILURE_RECEIVER)?,
                        },
                        other => return Err(unknown("playback_failure.failure_problem", other)),
                    },
                }
            }
            "disk_full" => diagnostic(PlaybackDiagnostic::DiskFull)?,
            "network" => diagnostic(PlaybackDiagnostic::Network)?,
            "internal" => diagnostic(PlaybackDiagnostic::Internal)?,
            "renderer" => diagnostic(PlaybackDiagnostic::Renderer)?,
            other => return Err(unknown("playback_failure.failure", other)),
        })
    }
}
