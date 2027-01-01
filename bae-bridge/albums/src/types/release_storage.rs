use bae_bridge_shared::{BridgeAwaitedOriginal, BridgeOtherDevice, BridgeUnavailableOriginals};
use bae_records::ReleaseStorageState;

/// Where a release's files are: on another device that alone has its audio,
/// so that this device can't play it; on this computer, which keeps the library
/// and can't read the `unavailable` originals; on the one device holding its
/// originals; or in storage, with whether this device keeps them offline.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleaseStorageState {
    OnOtherDevice { device: BridgeOtherDevice },
    OnThisComputer { unavailable: Option<BridgeUnavailableOriginals> },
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
            (Some(device), _) | (None, ReleaseStorageState::OnOtherDevice(device)) => {
                Self::OnOtherDevice { device: BridgeOtherDevice::from_core(device) }
            }
            (None, ReleaseStorageState::OnThisComputer { unavailable }) => Self::OnThisComputer {
                unavailable: unavailable.map(BridgeUnavailableOriginals::from_core),
            },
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
    /// A pin that waits for an original on the computer that keeps the library.
    Waiting {
        original: BridgeAwaitedOriginal,
    },
    Failed {
        error: bae_bridge_shared::BridgeError,
    },
    Available,
}
