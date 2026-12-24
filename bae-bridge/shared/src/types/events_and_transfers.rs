impl crate::BridgeUploadProgress {
    pub fn from_core(progress: bae_records::UploadProgress) -> Self {
        let activity = crate::BridgeUploadActivity::from_core(progress.activity());
        let bae_records::UploadProgress { queued, uploading } = progress;
        Self { queued, uploading, activity }
    }
}

/// The activity exposed by coven's committed upload queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeUploadActivity {
    Uploading,
    Queued,
}

/// The step a release's upload is at. Mirrors `UploadStep`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeUploadStep {
    /// None of its files is being sent, and the original of this one is
    /// missing: its move waits for the person to restore it.
    WaitingForFile { file_name: String },
    /// Its files are being sent.
    Sending,
    /// Its files wait their turn.
    Queued,
}

/// A release's storage state, as its Storage Manager row shows it: where its
/// files are, in the order the list sorts by storage, or what its queues hold
/// of it. Its Storage sheet states the change on its way as one of these.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageRowStatus {
    /// The download queue holds a pin of it failed, with the error.
    DownloadFailed {
        error: String,
    },
    /// Its move to the cloud failed because this file's original changed
    /// since import; cancelling the release's transition ends the move.
    MoveFailed {
        file_name: String,
    },
    /// The download queue holds a move-to-this-device of it failed, with the error.
    MoveToThisDeviceFailed {
        error: String,
    },
    /// Files of it are in this device's upload queue.
    Uploading {
        step: BridgeUploadStep,
    },
    Pinning {
        step: BridgeDownloadEntryStep,
    },
    /// The download queue holds a move-to-this-device of it, waiting or downloading.
    MovingToThisDevice {
        step: BridgeDownloadEntryStep,
    },
    OnOneDevice,
    Pinned,
    InStorage,
}

/// Where a release stands in the download queue while its files are coming to
/// this device or into a folder.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDownloadEntryStep {
    /// Waiting its turn.
    Queued,
    /// Downloading.
    Running,
}

mirror_enum! {
    crate::BridgeDownloadEntryStep = bae_transfers::PendingDownloadStep,
    from_core: pub fn,
    variants: { Queued, Running },
}

impl crate::BridgeStorageRowStatus {
    /// The status that states the change on its way.
    pub fn from_change(change: bae_transfers::ReleaseChange) -> Self {
        use bae_transfers::{DownloadKind, ReleaseChange};
        match change {
            ReleaseChange::Uploading { step } => {
                Self::Uploading { step: crate::BridgeUploadStep::from_core(step) }
            }
            ReleaseChange::Downloading { kind, step } => {
                let step = crate::BridgeDownloadEntryStep::from_core(step);
                match kind {
                    DownloadKind::Pin => Self::Pinning { step },
                    DownloadKind::MoveToThisDevice => Self::MovingToThisDevice { step },
                }
            }
        }
    }
}

/// How many files wait and how many are being sent, and the phase that
/// makes. How far they have gone is in the upload `FastValueStream`s.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeUploadProgress {
    pub queued: u32,
    pub uploading: u32,
    pub activity: BridgeUploadActivity,
}

/// A catalog key whose message takes `count`, and the count: a part of a
/// queue summary line, or a browse summary's count line. Declares
/// `bae_types::count_label::CountLabel`.
pub type BridgeCountLabel = bae_types::count_label::CountLabel;

#[uniffi::remote(Record)]
pub struct BridgeCountLabel {
    pub key: String,
    pub count: u64,
}

/// One count of a release transfer's summary line, and where the files it
/// counts stand. Mirrors `TransferCount`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTransferCount {
    pub label: BridgeCountLabel,
    pub stage: BridgeTransferStage,
}

/// Mirrors `TransferStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTransferStage {
    Moving,
    Waiting,
    Done,
}

mirror_enum! {
    BridgeTransferStage = bae_transfers::TransferStage,
    from_core: pub fn,
    variants: { Moving, Waiting, Done },
}

mirror_struct! {
    BridgeTransferCount = bae_transfers::TransferCount,
    from_core: pub fn,
    fields: {
        label,
        stage: (BridgeTransferStage),
    },
}

/// Localization key for one release's upload phase alone, the word beside
/// its progress bar. The UI resolves it against the `Core` table.
#[uniffi::export]
pub fn bridge_upload_activity_key(activity: BridgeUploadActivity) -> String {
    match activity {
        BridgeUploadActivity::Uploading => "core.outbox.phase.uploading",
        BridgeUploadActivity::Queued => "core.outbox.phase.queued",
    }
    .to_string()
}

mirror_enum! {
    crate::BridgeUploadStep = bae_records::UploadStep,
    from_core: pub fn,
    variants: { WaitingForFile { file_name }, Sending, Queued },
}

mirror_enum! {
    crate::BridgeUploadActivity = bae_records::UploadActivity,
    from_core: pub fn,
    variants: { Uploading, Queued },
}
