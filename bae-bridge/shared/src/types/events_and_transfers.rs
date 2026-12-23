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
