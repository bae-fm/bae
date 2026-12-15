use super::*;

/// The line naming the device a release's audio is on follows coven's
/// registration of that device: active, removed, replaced when it was reset,
/// and removed when its person was removed from the library, whatever its own
/// registration still says.
#[test]
fn the_other_device_follows_its_registration_and_its_person() {
    use coven::DeviceState;
    let name = || "Device B".to_string();
    assert_eq!(
        OtherDevice::registered(name(), DeviceState::Active, false),
        OtherDevice::Active { name: name() }
    );
    assert_eq!(
        OtherDevice::registered(name(), DeviceState::Removed, false),
        OtherDevice::Former { name: name(), state: FormerDeviceState::Removed }
    );
    assert_eq!(
        OtherDevice::registered(name(), DeviceState::Replaced, false),
        OtherDevice::Former { name: name(), state: FormerDeviceState::Replaced }
    );
    assert_eq!(
        OtherDevice::registered(name(), DeviceState::Active, true),
        OtherDevice::Former { name: name(), state: FormerDeviceState::Removed },
        "a removed person's devices are removed with them"
    );
    assert_eq!(
        OtherDevice::registered(name(), DeviceState::Replaced, true),
        OtherDevice::Former { name: name(), state: FormerDeviceState::Replaced },
        "a replaced device stays replaced when its person is removed"
    );
}
