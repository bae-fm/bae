use bae_bridge_shared::BridgeOtherDevice;
use bae_records::ReleaseStorageState;

/// Where a release's files are: on another device that alone has its audio,
/// so that this device can't play it, on the one device holding its
/// originals, or in storage, with whether this device keeps them offline.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleaseStorageState {
    OnOtherDevice { device: BridgeOtherDevice },
    OnOneDevice,
    InStorage { pinned: bool },
}

impl BridgeReleaseStorageState {
    /// Where a release's files are, from the state its files give and the
    /// other device its audio is on, when it is on one. Audio on another
    /// device is a file that storage lacks, so such a release is never in
    /// storage.
    pub(crate) fn of(state: ReleaseStorageState, device: Option<bae_store::OtherDevice>) -> Self {
        match (device, state) {
            (Some(device), _) => {
                Self::OnOtherDevice { device: BridgeOtherDevice::from_core(device) }
            }
            (None, ReleaseStorageState::OnOneDevice) => Self::OnOneDevice,
            (None, ReleaseStorageState::InStorage { pinned }) => Self::InStorage { pinned },
        }
    }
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
        error: bae_bridge_shared::BridgeError,
    },
    Available,
}
