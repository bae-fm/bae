/// Where a release's files are: on the one device holding its originals, or
/// in storage, with whether this device keeps them offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleaseStorageState {
    OnOneDevice,
    InStorage { pinned: bool },
}

mirror_enum! {
    BridgeReleaseStorageState = bae_views::album_detail::ReleaseStorageState,
    from_core: pub fn,
    variants: { OnOneDevice, InStorage { pinned } },
}

/// Where a release stands in being moved to this device: its entry in the
/// download queue, when it is a move-to-this-device.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMoveToThisDeviceStatus {
    /// Waiting its turn.
    Queued,
    /// Downloading its files into the person's folder; how many bytes is the
    /// release's value in the download `FastValueStream`.
    Making,
    Failed {
        error: String,
    },
}

/// What the album-detail download control shows for one release: the join of
/// the release's pin state, the transitions core offers it, and its entry in
/// the download queue.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeReleaseDownloadStatus {
    Downloaded,
    /// Waiting its turn.
    Queued,
    /// Bytes are arriving; how many is the release's value in the download
    /// `FastValueStream`.
    Downloading,
    Failed {
        error: String,
    },
    Available,
}
