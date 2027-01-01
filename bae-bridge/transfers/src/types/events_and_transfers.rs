//! The records of uploads, downloads, moves and saves.

use crate::screens::TransfersFastValueStream;
#[cfg(not(desktop))]
use bae_bridge_shared::BridgeCountLabel;
use bae_bridge_shared::BridgeError;

/// A release one upload command refused to move, and why. Mirrors
/// `RefusedUpload`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeRefusedUpload {
    pub release_id: String,
    /// The title of the release's album; `None` when the library no longer has
    /// the release.
    pub album_title: Option<String>,
    pub error: BridgeError,
}

/// What one upload command did with a selection. A release of it that no
/// longer offers Upload is in neither list, and both are empty when none did.
/// Mirrors `UploadReleasesOutcome`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeUploadReleasesOutcome {
    /// The releases whose files now move.
    pub release_ids: Vec<String>,
    /// The releases that could not move, with why.
    pub refusals: Vec<BridgeRefusedUpload>,
}

mirror_struct! {
    BridgeRefusedUpload = bae_transfers::RefusedUpload,
    from_core: fn,
    fields: { release_id, album_title, error: (BridgeError) },
}

mirror_struct! {
    BridgeUploadReleasesOutcome = bae_transfers::UploadReleasesOutcome,
    from_core: pub(crate) fn,
    fields: { release_ids, refusals: (each BridgeRefusedUpload) },
}

/// How far uploading files have got: their bytes done of their bytes in
/// all, and the share of them done, from 0 to 1, which the bar fills to.
/// Mirrors `UploadBar`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeUploadBar {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub fraction: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeUploadFileState {
    Waiting,
    Uploading,
}

/// How far the files being sent have gone together and how fast they go.
/// Mirrors `UploadTransfer`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeUploadTransfer {
    pub bar: Option<BridgeUploadBar>,
    /// Bytes per second.
    pub throughput_bps: u64,
}

/// How far a release's upload has got, of its whole size, and how fast its
/// files being sent go together. Mirrors `ReleaseUploadTransfer`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeReleaseUploadTransfer {
    pub bar: BridgeUploadBar,
    /// Bytes per second.
    pub throughput_bps: u64,
}

/// What `feed_outbox_transfers` hands the host: the two streams one read of
/// the outbox's transfers writes.
#[derive(uniffi::Enum)]
pub enum BridgeOutboxFeeds {
    Streams {
        /// Each release with files being sent, by release id. A failed read
        /// empties the stream and is pulled as an error; the next read fills
        /// it again.
        releases: std::sync::Arc<TransfersFastValueStream>,
        /// The files being sent together, under the one key `""` while any
        /// file is being sent; with none, it holds nothing. A failed read is
        /// told as the releases' stream's is.
        total: std::sync::Arc<TransfersFastValueStream>,
    },
}

/// A queued download's phase. How far an active one has gone is its
/// release's value in the download `TransfersFastValueStream`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeDownloadState {
    Queued,
    Active,
    /// A pin that waits for an original on the computer that keeps the library.
    Waiting {
        original: bae_bridge_shared::BridgeAwaitedOriginal,
    },
    Failed {
        error: bae_bridge_shared::BridgeError,
    },
}

/// Byte progress for the active download, and how fast it has gone since it
/// began, in bytes per second, once it has moved bytes.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeDownloadTransferProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub fraction: f64,
    pub throughput_bps: Option<u64>,
}

/// How far a release being moved to this device has downloaded: the bytes of the file
/// coven is downloading, and of every file of the release, with the share
/// of the release's bytes downloaded, from 0 to 1, which its bar fills to.
/// Mirrors `MoveToThisDeviceTransferProgress`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeMoveToThisDeviceProgress {
    pub file: Option<BridgeMoveToThisDeviceFileProgress>,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub fraction: f64,
}

/// Byte progress of the file coven is downloading into the chosen folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMoveToThisDeviceFileProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
}

/// The release and file streams from one read of moves to this device.
#[derive(uniffi::Enum)]
pub enum BridgeMoveToThisDeviceFeeds {
    Streams {
        /// The progress of each release moving to this device, by release id.
        releases: std::sync::Arc<TransfersFastValueStream>,
        /// The share of each file downloading into the chosen folder, by file id.
        files: std::sync::Arc<TransfersFastValueStream>,
    },
}

/// What the library holds now for a queued release: what its queue row
/// shows. Mirrors `QueuedRelease`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeQueuedRelease {
    /// The release's album title.
    pub title: String,
}

/// What a queued download does. Mirrors `DownloadKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDownloadKind {
    /// Keeps the release's files on this device.
    Pin,
    /// Downloads the release's files into the person's folder and makes the
    /// release local.
    MoveToThisDevice,
}

mirror_enum! {
    BridgeDownloadKind = bae_transfers::DownloadKind,
    from_core: pub(crate) fn,
    variants: { Pin, MoveToThisDevice },
}

/// The Pinning screen's summary line for the download queue's counts
/// `total`: its parts in core's order, which the UI resolves and joins. Only
/// a phone has the Pinning screen, and a phone's download queue holds only
/// pins; a desktop's holds moves-to-this-device too, which these words would call
/// pinning, so it has no such line.
#[cfg(not(desktop))]
#[uniffi::export]
pub fn bridge_pin_summary_parts(total: BridgeDownloadProgress) -> Vec<BridgeCountLabel> {
    let BridgeDownloadProgress { queued, active, waiting, failed } = total;
    bae_transfers::ReleaseQueueProgress { queued, active, failed }.pin_summary_parts(waiting)
}

/// Per-state counts for the download queue, per release or overall.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDownloadProgress {
    pub queued: u32,
    pub active: u32,
    /// Pins that wait for an original on the computer that keeps the library.
    pub waiting: u32,
    pub failed: u32,
}

/// A queued export's phase. Mirrors `OutputPhase`; how far an active one
/// has got is its value in the export `TransfersFastValueStream`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeOutputState {
    Queued,
    Active,
    Failed { error: bae_bridge_shared::BridgeError },
}

/// What a queued output produces; a save carries its preset's name as it was
/// when queued. Mirrors `OutputKind`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeOutputKind {
    Export,
    Save { preset_name: String },
}

/// A value core sends many times a second about a transfer, as one key of a
/// `TransfersFastValueStream` holds it. A stream holds one variant for every
/// key.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeTransfersFastValue {
    /// How far a release's upload has got, of its whole size, and how fast
    /// its files being sent go together; keyed by release.
    ReleaseUpload { transfer: BridgeReleaseUploadTransfer },
    /// How far the files being sent have gone together, and how fast; a
    /// stream's one key, `""`, while any file is being sent.
    UploadTotal { transfer: BridgeUploadTransfer },
    /// The share of a file in flight its object has moved, from 0 to 1;
    /// keyed by file.
    FileShare { fraction: f64 },
    /// A pinning release's bytes and rate; keyed by release.
    Download { progress: BridgeDownloadTransferProgress },
    /// How far a release being moved to this device has downloaded into the
    /// person's folder; keyed by release, in the download stream.
    MoveToThisDevice { progress: BridgeMoveToThisDeviceProgress },
    /// An exporting release's percent; keyed by release.
    ExportPercent { percent: u8 },
}
