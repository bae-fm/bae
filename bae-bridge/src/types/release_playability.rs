//! Whether this device can play a release, and the line a release this
//! device can't play shows.

use super::{BridgeFormerDeviceState, BridgeMessage, BridgeMessageArg};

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

/// The other device a release's audio is on. Mirrors
/// `bae_store::OtherDevice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeOtherDevice {
    Active { name: String },
    Former { name: String, state: BridgeFormerDeviceState },
}

mirror_enum! {
    BridgeOtherDevice = bae_store::OtherDevice,
    from_core: pub fn,
    variants: {
        Active { name },
        Former { name, state: (BridgeFormerDeviceState) },
    },
}

/// The line a release shows when this device can't play it, or `None` when
/// it can. A release on another device names that device ("On Dima's Mac"),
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

impl BridgeOtherDevice {
    /// The line naming this device as the one a release's audio is on
    /// ("On Dima's Mac"), saying so when it was removed from the library or
    /// replaced: what a release this device can't play shows, and what
    /// playing it says.
    pub(crate) fn line(&self) -> BridgeMessage {
        let message = |key: &str, name: &str| BridgeMessage {
            key: key.to_string(),
            args: vec![BridgeMessageArg::new("device", name.to_string())],
        };
        match self {
            BridgeOtherDevice::Active { name } => message("core.release.on_device", name),
            BridgeOtherDevice::Former { name, state } => message(
                match state {
                    BridgeFormerDeviceState::Removed => "core.release.on_removed_device",
                    BridgeFormerDeviceState::Replaced => "core.release.on_replaced_device",
                },
                name,
            ),
        }
    }
}

#[cfg(test)]
#[path = "release_playability_tests.rs"]
mod tests;
