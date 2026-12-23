use nokhwa::utils::CameraInfo;
use windows::Devices::Enumeration::{DeviceAccessInformation, DeviceAccessStatus, DeviceClass};

use super::CameraFailure;

/// Windows asks no one as a desktop program opens a camera: the person turns
/// access on or off in Settings.
pub(super) fn request_access() -> Result<(), CameraFailure> {
    Ok(())
}

/// Whether Settings keeps bae from the cameras.
pub(super) fn access_off(_: &[CameraInfo]) -> bool {
    let status = DeviceAccessInformation::CreateFromDeviceClass(DeviceClass::VideoCapture)
        .and_then(|access| access.CurrentStatus());
    match status {
        Ok(status) => {
            matches!(status, DeviceAccessStatus::DeniedByUser | DeviceAccessStatus::DeniedBySystem)
        }
        Err(error) => {
            tracing::warn!(%error, "could not read the camera access setting");
            false
        }
    }
}
