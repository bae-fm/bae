use super::*;
use bae_records::OtherDevice;
use bae_store::FormerDeviceState;
use bae_views::album_detail::ReleasePlayability;

/// The line core gives a release with `playability`.
fn line_of(playability: ReleasePlayability) -> Option<BridgeMessage> {
    bridge_release_playability_line(&BridgeReleasePlayability::from_core(playability))
}

/// `key` naming the device "Device Name".
fn naming_the_device(key: &str) -> Option<BridgeMessage> {
    Some(BridgeMessage {
        key: key.to_string(),
        args: vec![BridgeMessageArg::new("device", "Device Name".to_string())],
    })
}

/// A release this device plays shows no line; one on another device names
/// that device, and says when a member removed it or it was replaced.
#[test]
fn a_release_on_another_device_names_that_device() {
    let name = || "Device Name".to_string();
    assert_eq!(line_of(ReleasePlayability::Playable), None);
    assert_eq!(
        line_of(ReleasePlayability::OnOtherDevice(OtherDevice::Active { name: name() })),
        naming_the_device("core.release.on_device")
    );
    assert_eq!(
        line_of(ReleasePlayability::OnOtherDevice(OtherDevice::Former {
            name: name(),
            state: FormerDeviceState::Removed,
        })),
        naming_the_device("core.release.on_removed_device")
    );
    assert_eq!(
        line_of(ReleasePlayability::OnOtherDevice(OtherDevice::Former {
            name: name(),
            state: FormerDeviceState::Replaced,
        })),
        naming_the_device("core.release.on_replaced_device")
    );
}
