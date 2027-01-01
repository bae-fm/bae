//! Everything sync is doing on this device, as the activity indicator and
//! the Activity panel show it.

use bae_bridge_shared::{BridgeError, BridgeQueueWait, BridgeStorageLocation, BridgeSyncShown};

use super::BridgeTransferBatch;
use crate::BridgeSyncIndicator;

/// The sync state shown by the Sync page and the status line.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSyncStatusSnapshot {
    pub shown: BridgeSyncShown,
    pub setup_running: bool,
    pub cloud_home: BridgeCloudHome,
    pub undone_setup: Option<BridgeUndoneStorageSetup>,
}

/// The library's cloud home, as this device knows it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeCloudHome {
    /// No storage location is recorded and no setup runs.
    Absent,
    /// A setup runs and has recorded no location yet.
    SettingUp,
    /// Where this device has recorded the library is stored in the cloud.
    Recorded { location: BridgeStorageLocation },
    /// This computer keeps the library.
    KeptHere,
    /// Another computer keeps the library, called `computer`, and how this
    /// device is connected to it; no `route` while it isn't.
    KeptOn { computer: String, route: Option<BridgeComputerRoute> },
}

/// How a device is connected to the computer that keeps its library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeComputerRoute {
    LocalNetwork,
    Internet,
}

impl BridgeComputerRoute {
    fn from_core(route: coven::ComputerRoute) -> Option<Self> {
        match route {
            coven::ComputerRoute::Local => Some(Self::LocalNetwork),
            coven::ComputerRoute::External | coven::ComputerRoute::Relay => Some(Self::Internet),
            coven::ComputerRoute::None => None,
        }
    }
}

impl BridgeCloudHome {
    pub(crate) fn from_core(value: bae_sync_status::CloudHome) -> Result<Self, bae_store::DbError> {
        Ok(match value {
            bae_sync_status::CloudHome::Absent => Self::Absent,
            bae_sync_status::CloudHome::SettingUp => Self::SettingUp,
            bae_sync_status::CloudHome::Recorded(location) => {
                Self::Recorded { location: BridgeStorageLocation::from_core(location)? }
            }
            bae_sync_status::CloudHome::KeptHere => Self::KeptHere,
            bae_sync_status::CloudHome::KeptOn(computer) => {
                let bae_sync_status::KeepingComputer { name, route } = computer;
                Self::KeptOn { computer: name, route: BridgeComputerRoute::from_core(route) }
            }
        })
    }
}

/// The counts and hold shown by a line that follows the download queue.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeDownloadQueueActivity {
    pub batch: BridgeTransferBatch,
    pub wait: Option<BridgeQueueWait>,
    pub paused: bool,
}

/// A line of the Activity panel whose share the Activity button's ring can
/// show: the transfer lines in the panel's order, then Syncing changes, which
/// the ring shows only while no other of them moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRingLine {
    Uploading,
    Pinning,
    MovingToThisDevice,
    DownloadingMetadata,
    SyncingChanges,
}

/// The ring the Activity button shows while files move or metadata downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeActivityRing {
    /// It fills as far as `line`'s bar in the Activity panel, the first line
    /// that moves.
    Fills { line: BridgeRingLine },
    /// Its arc turns: what moves counts in no line.
    Turns,
}

/// The mark the Activity button shows for what this device is doing, beside
/// the warning mark of a problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeActivityMark {
    /// Files move or metadata downloads.
    Ring { ring: BridgeActivityRing },
    /// A queue is held, or metadata only waits while the Activity panel is
    /// open.
    Pause,
}

/// The mark of the Activity button for `indicator`, `panel_open` while the
/// Activity panel is open; none when the button has nothing to show but a
/// problem. Metadata that only waits does not make the button appear, and an
/// open panel keeps its button with the pause symbol.
#[uniffi::export]
pub fn bridge_activity_mark(
    indicator: BridgeSyncIndicator,
    panel_open: bool,
) -> Option<BridgeActivityMark> {
    if let Some(ring) = indicator.ring {
        Some(BridgeActivityMark::Ring { ring })
    } else if indicator.held || (panel_open && indicator.metadata_waiting) {
        Some(BridgeActivityMark::Pause)
    } else {
        None
    }
}

/// A storage setup that ended undone, and why: its line says storage isn't
/// set up and to set it up again.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeUndoneStorageSetup {
    /// Which setup it was, for dismissing it.
    pub operation: i64,
    pub error: BridgeError,
}

/// What the person's retry came to: the first sync pass after the request.
/// Mirrors `bae_sync_status::SyncRetryOutcome`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeSyncRetryOutcome {
    /// The pass reached its read end.
    Synced,
    /// The pass failed, or a failure only the person can clear holds every
    /// pass. The error renders through its own line.
    Failed { error: BridgeError },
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
                Self::Failed { error: BridgeError::from_core(error) }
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
    Failed { error: BridgeError },
}

impl BridgeAccessKeyOutcome {
    pub(crate) fn from_core(outcome: bae_sync_status::AccessKeyOutcome) -> Self {
        match outcome {
            bae_sync_status::AccessKeyOutcome::Saved { replaced } => Self::Saved { replaced },
            bae_sync_status::AccessKeyOutcome::Refused => Self::Refused,
            bae_sync_status::AccessKeyOutcome::Cancelled => Self::Cancelled,
            bae_sync_status::AccessKeyOutcome::Failed(error) => {
                Self::Failed { error: BridgeError::from_core(error) }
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
