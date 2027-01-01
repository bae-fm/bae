use super::{
    BridgeDownloadKind, BridgeDownloadOp, BridgeOutputOp, BridgeStorageFilter,
    BridgeStorageInspectorFile,
};
use bae_bridge_shared::{BridgeOriginalProblem, BridgeUnavailableOriginals};

/// The releases the Storage Manager's inspector asks about: the ones selected
/// in the list under `filter` and the `search` text.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageInspectorRequest {
    pub filter: BridgeStorageFilter,
    pub search: String,
    pub selected: Vec<String>,
}

/// What the Storage Manager's inspector shows of the one release the list has
/// among the selected ones.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeStorageInspector {
    pub release_id: String,
    /// The release's entry in each transfer queue that holds one: downloads,
    /// then exports, then uploads; while coven fetches the copies its pins
    /// wait for, that fetch after its download.
    pub transfers: Vec<BridgeStorageInspectorTransfer>,
    /// The file the release's upload waits for, whose original is gone.
    pub waiting_file: Option<String>,
    /// On the computer that keeps the library, the release's originals that it
    /// can't read.
    #[uniffi(default = None)]
    pub unavailable: Option<BridgeUnavailableOriginals>,
    /// Whether the release has a file.
    pub has_files: bool,
    pub files: Vec<BridgeStorageInspectorFile>,
}

/// What is wrong with a file's original.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFileProblem {
    /// The original is gone, so the move's upload waits for it.
    OriginalMissing,
    /// The original changed since import, so the move failed.
    OriginalChanged,
    /// This computer keeps the library and can't read the original, which the
    /// library still reads where it is.
    Unavailable { problem: BridgeOriginalProblem },
}

/// Where a release's file stands while the release pins or moves to this
/// device.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFileDownload {
    Waiting {
        kind: BridgeDownloadKind,
    },
    /// How far the download has come is the transfer keyed by `file_id`.
    Downloading {
        kind: BridgeDownloadKind,
        file_id: String,
    },
    Done,
}

/// The release named by an upload or a failed move.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeInspectedRelease {
    pub id: String,
    pub title: String,
    pub file_count: u64,
    pub total_size: u64,
}

/// The release's entry in one transfer queue. Pausing a whole queue is the
/// Storage Manager's footer's, not the release's.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeStorageInspectorTransfer {
    /// `summary` counts the release's files by where its pin or its move to
    /// this device has got with them, each count left out at zero, while the
    /// download waits or runs.
    Download {
        operation: BridgeDownloadOp,
        summary: Option<Vec<super::BridgeTransferCount>>,
    },
    Output {
        operation: BridgeOutputOp,
    },
    /// The release's files waiting in this device's upload queue, with its
    /// album's title and its files' count and total size, which name the
    /// upload while it waits for a missing original.
    Upload {
        release: BridgeInspectedRelease,
        upload: super::BridgeReleaseUpload,
    },
    /// The release's move to the cloud that failed, with the album's title and
    /// its files' count and total size.
    MoveFailed {
        release: BridgeInspectedRelease,
        failure: bae_bridge_shared::BridgeMoveFailure,
    },
}
