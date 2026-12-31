use super::{BridgeFormerDeviceState, BridgeMessage, BridgeMessageArg};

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

impl BridgeOtherDevice {
    /// The line naming this device as the one that alone has a release's audio
    /// ("Only on Dima's Mac"), saying so when it was removed from the library
    /// or replaced: what a release this device can't play shows, and what
    /// playing it says.
    pub fn line(&self) -> BridgeMessage {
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

/// [`BridgeOtherDevice::line`], for the apps.
#[uniffi::export]
pub fn bridge_other_device_line(device: &BridgeOtherDevice) -> BridgeMessage {
    device.line()
}
