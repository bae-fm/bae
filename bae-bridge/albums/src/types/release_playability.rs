//! Whether this device can play a release, and the line a release this
//! device can't play shows.

use super::BridgeMessage;
use bae_bridge_shared::BridgeOtherDevice;

/// Whether this device can play a release now, and why not: the audio of a
/// release on another device only plays here once that device moves it to the
/// cloud.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleasePlayability {
    Playable,
    OnOtherDevice { device: BridgeOtherDevice },
}

impl BridgeReleasePlayability {
    /// Whether a release plays here, from the other device its audio is on,
    /// when it is on one.
    pub(crate) fn of(device: Option<bae_store::OtherDevice>) -> Self {
        match device {
            None => Self::Playable,
            Some(device) => Self::OnOtherDevice { device: BridgeOtherDevice::from_core(device) },
        }
    }
}

/// The line a release shows when this device can't play it, or `None` when
/// it can. A release on another device names that device ("Only on Dima's Mac"),
/// and says so when the device was removed from the library or replaced.
#[uniffi::export]
pub fn bridge_release_playability_line(
    playability: &BridgeReleasePlayability,
) -> Option<BridgeMessage> {
    match playability {
        BridgeReleasePlayability::Playable => None,
        BridgeReleasePlayability::OnOtherDevice { device } => Some(device.line()),
    }
}

#[cfg(test)]
#[path = "release_playability_tests.rs"]
mod tests;
