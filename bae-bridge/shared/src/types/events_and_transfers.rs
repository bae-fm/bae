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

/// A release's move to the cloud that failed because the original of the file
/// named `changed` changed since import, with the text of the error behind the
/// failure when coven kept it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMoveFailure {
    pub changed: String,
    pub detail: Option<String>,
}

impl BridgeMoveFailure {
    /// From a storage row's failed move: the changed file's name and the
    /// error's text.
    pub fn from_core((changed, detail): (&str, Option<&str>)) -> Self {
        Self { changed: changed.to_string(), detail: detail.map(str::to_string) }
    }
}

/// A release's files whose originals this computer, which keeps the library,
/// can't read. Mirrors `bae_records::UnavailableOriginals`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeUnavailableOriginals {
    /// What is wrong with the first of them, in the order of their names.
    pub problem: crate::BridgeOriginalProblem,
    /// That file's name.
    pub file_name: String,
    /// How many of the release's files have the same problem.
    pub files: u32,
}

mirror_struct! {
    BridgeUnavailableOriginals = bae_records::UnavailableOriginals,
    from_core: pub fn,
    fields: { problem: (crate::BridgeOriginalProblem), file_name, files },
}

/// The original a pin waits for, which the computer that keeps the library
/// can't read. Mirrors `bae_transfers::AwaitedOriginal`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeAwaitedOriginal {
    /// The file's name.
    pub file_name: String,
    pub problem: crate::BridgeOriginalProblem,
    /// The name of the computer that keeps the library.
    pub computer: String,
}

mirror_struct! {
    BridgeAwaitedOriginal = bae_transfers::AwaitedOriginal,
    from_core: pub fn,
    fields: { file_name, problem: (crate::BridgeOriginalProblem), computer },
}

/// A release's storage state, as its Storage Manager row shows it: where its
/// files are, or what its queues hold of it. Its Storage sheet states the
/// change on its way as one of these.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageRowStatus {
    /// The download queue holds a pin of it failed, with why.
    DownloadFailed {
        error: crate::BridgeError,
    },
    /// Its move to the cloud failed because this file's original changed
    /// since import; cancelling the release's transition ends the move.
    MoveFailed {
        file_name: String,
    },
    /// The download queue holds a move-to-this-device of it failed, with why.
    MoveToThisDeviceFailed {
        error: crate::BridgeError,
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
    /// The download queue holds a pin of it that waits for an original on the
    /// computer that keeps the library.
    WaitingToPin {
        original: BridgeAwaitedOriginal,
    },
    /// This computer keeps the library and has the release's files, except the
    /// `unavailable` originals, which it can't read.
    OnThisComputer {
        unavailable: Option<BridgeUnavailableOriginals>,
    },
    /// This other device alone has its audio.
    OnOtherDevice {
        device: crate::BridgeOtherDevice,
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
        use bae_transfers::ReleaseChange;
        use coven::DownloadKind;
        match change {
            ReleaseChange::Uploading { step } => {
                Self::Uploading { step: crate::BridgeUploadStep::from_core(step) }
            }
            ReleaseChange::Downloading { kind, step } => {
                let step = crate::BridgeDownloadEntryStep::from_core(step);
                match kind {
                    DownloadKind::Pin => Self::Pinning { step },
                    DownloadKind::Move => Self::MovingToThisDevice { step },
                }
            }
            ReleaseChange::WaitingToPin { original } => {
                Self::WaitingToPin { original: BridgeAwaitedOriginal::from_core(original) }
            }
        }
    }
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

/// The line that says why a pin waits, naming the file and the computer. Its
/// arguments are in the order of the English words, which Apple's catalog takes
/// them in.
#[uniffi::export]
pub fn bridge_awaited_original_line(original: &BridgeAwaitedOriginal) -> crate::BridgeMessage {
    use crate::{BridgeMessageArg, BridgeOriginalProblem};
    let file = BridgeMessageArg::new("file", original.file_name.clone());
    let computer = BridgeMessageArg::new("computer", original.computer.clone());
    let (key, args) = match original.problem {
        BridgeOriginalProblem::Missing => {
            ("core.queue.wait.original_missing", vec![file, computer])
        }
        BridgeOriginalProblem::Changed => {
            ("core.queue.wait.original_changed", vec![file, computer])
        }
        BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable => {
            ("core.queue.wait.original_unreadable", vec![computer, file])
        }
    };
    crate::BridgeMessage { key: key.to_string(), args }
}

/// Localization key for the word that states a release with originals that the
/// computer that keeps the library can't read. The UI resolves the key against
/// the `Core` table.
#[uniffi::export]
pub fn bridge_original_problem_key(problem: crate::BridgeOriginalProblem) -> String {
    use crate::BridgeOriginalProblem;
    match problem {
        BridgeOriginalProblem::Missing => "core.release.unavailable_original.missing",
        BridgeOriginalProblem::Changed => "core.release.unavailable_original.changed",
        BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable => {
            "core.release.unavailable_original.unreadable"
        }
    }
    .to_string()
}

/// Localization key for the words of one release's upload step alone, beside
/// its progress bar. An upload that waits for a missing original is queued, and
/// the app names the file apart from these words. The UI resolves the key
/// against the `Core` table.
#[uniffi::export]
pub fn bridge_upload_step_key(step: BridgeUploadStep) -> String {
    match step {
        BridgeUploadStep::Sending => "core.outbox.phase.uploading",
        BridgeUploadStep::WaitingForFile { .. } | BridgeUploadStep::Queued => {
            "core.outbox.phase.queued"
        }
    }
    .to_string()
}

mirror_enum! {
    crate::BridgeUploadStep = bae_records::UploadStep,
    from_core: pub fn,
    variants: { WaitingForFile { file_name }, Sending, Queued },
}
