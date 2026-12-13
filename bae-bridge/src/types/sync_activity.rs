//! Everything sync is doing on this device, as the activity indicator and
//! the Activity panel show it.

/// The sync state shown by the Sync page and the status line.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSyncStatusSnapshot {
    pub shown: bae_bridge_shared::BridgeSyncShown,
    pub setup_running: bool,
    pub has_cloud_home: bool,
    pub undone_setup: Option<super::BridgeUndoneStorageSetup>,
}

/// The counts and hold shown by a line that follows the download queue.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeDownloadQueueActivity {
    pub batch: super::BridgeTransferBatch,
    pub wait: Option<super::BridgeQueueWait>,
    pub paused: bool,
}

/// A transfer line of the Activity panel, as the stream of the Activity bars
/// keys its bar: under the line's number as decimal text, `"0"` for
/// Uploading. Each app builds a line's key from its number, so no app spells
/// a key of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[repr(u8)]
pub enum BridgeActivityLine {
    Uploads = 0,
    Pins = 1,
    MovingToThisDevice = 2,
}

impl BridgeActivityLine {
    /// The key the stream of the Activity bars holds this line's bar under.
    pub(crate) fn stream_key(self) -> Vec<u8> {
        (self as u8).to_string().into_bytes()
    }
}

/// What the person's retry came to: the first sync pass after the request.
/// Mirrors `bae_sync_status::SyncRetryOutcome`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeSyncRetryOutcome {
    /// The pass reached its read end.
    Synced,
    /// The pass failed, or a failure only the person can clear holds every
    /// pass. The error renders through its own line.
    Failed { error: super::BridgeError },
    /// The storage provider asked every request to wait until `until`; the
    /// pass runs once it ends. The UI formats `until` for the locale into the
    /// line's `until` argument.
    CoolingDown { until: std::time::SystemTime },
    /// Sync isn't running, so no pass followed the request.
    NotSyncing,
}

impl BridgeSyncRetryOutcome {
    pub(crate) fn from_core(outcome: bae_sync_status::SyncRetryOutcome) -> Self {
        match outcome {
            bae_sync_status::SyncRetryOutcome::Synced => Self::Synced,
            bae_sync_status::SyncRetryOutcome::Failed(error) => {
                Self::Failed { error: super::BridgeError::from_core(error) }
            }
            bae_sync_status::SyncRetryOutcome::CoolingDown { until } => Self::CoolingDown { until },
            bae_sync_status::SyncRetryOutcome::NotSyncing => Self::NotSyncing,
        }
    }
}

/// What using a new S3 key came to. Mirrors `bae_sync_status::AccessKeyOutcome`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeAccessKeyOutcome {
    /// The library uses the new key. `replaced` names the key the library
    /// recorded before, which the person deletes in the provider's console;
    /// none when the library already recorded the new key.
    Saved { replaced: Option<String> },
    /// S3 storage refused the key. Nothing changed.
    Refused,
    /// The person cancelled while bae checked the key. Nothing changed.
    Cancelled,
    /// Anything else, in its own line.
    Failed { error: super::BridgeError },
}

impl BridgeAccessKeyOutcome {
    pub(crate) fn from_core(outcome: bae_sync_status::AccessKeyOutcome) -> Self {
        match outcome {
            bae_sync_status::AccessKeyOutcome::Saved { replaced } => Self::Saved { replaced },
            bae_sync_status::AccessKeyOutcome::Refused => Self::Refused,
            bae_sync_status::AccessKeyOutcome::Cancelled => Self::Cancelled,
            bae_sync_status::AccessKeyOutcome::Failed(error) => {
                Self::Failed { error: super::BridgeError::from_core(error) }
            }
        }
    }
}

/// The line for a retry that didn't sync and has no error of its own: the
/// provider's cooldown, or sync not running. `None` for a synced retry, which
/// shows nothing, and a failed one, whose error has its line.
#[uniffi::export]
pub fn bridge_sync_retry_outcome_key(outcome: &BridgeSyncRetryOutcome) -> Option<String> {
    match outcome {
        BridgeSyncRetryOutcome::Synced | BridgeSyncRetryOutcome::Failed { .. } => None,
        BridgeSyncRetryOutcome::CoolingDown { .. } => {
            Some("core.sync.retry.cooling_down".to_string())
        }
        BridgeSyncRetryOutcome::NotSyncing => Some("core.sync.retry.not_syncing".to_string()),
    }
}
