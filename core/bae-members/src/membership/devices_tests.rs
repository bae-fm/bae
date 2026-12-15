use super::*;

/// A provider request to one of the accounts runs when a person confirms: coven
/// changes nothing and says to call again once it ends, which is not a failure
/// of the library, so the person is asked to try again.
#[test]
fn a_running_provider_request_asks_to_confirm_again() {
    let not_gone = coven::SyncError::CutOffRefused(coven::CutOffRefusal::DeviceNotGone);
    assert_eq!(device_cut_off(Err(not_gone)).unwrap(), DeviceCutOff::DeviceNotGone);
    let refused =
        device_cut_off(Err(coven::SyncError::CutOffRefused(coven::CutOffRefusal::NotStoreOwner)));
    assert!(matches!(refused, Err(coven::SyncError::CutOffRefused(_))), "{refused:?}");
    let running = Err(coven::SyncError::from(coven::DbError::ProviderRequestRunning));
    assert_eq!(device_cut_off(running).unwrap(), DeviceCutOff::ProviderRequestRunning);
    assert_eq!(device_cut_off(Ok(())).unwrap(), DeviceCutOff::Confirmed);
    let refused = device_cut_off(Err(coven::SyncError::NoStorage));
    assert!(matches!(refused, Err(coven::SyncError::NoStorage)), "{refused:?}");
}
