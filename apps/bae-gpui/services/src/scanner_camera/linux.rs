use std::io::ErrorKind;

use nokhwa::utils::CameraInfo;

use super::CameraFailure;

/// Linux asks no one before a program opens a camera.
pub(super) fn request_access() -> Result<(), CameraFailure> {
    Ok(())
}

/// Whether this account may not open one of the listed camera devices.
#[expect(clippy::disallowed_methods, reason = "a camera device is not one of the library's files")]
pub(super) fn access_off(devices: &[CameraInfo]) -> bool {
    devices.iter().any(|device| {
        let path = format!("/dev/video{}", device.index());
        std::fs::File::options()
            .read(true)
            .write(true)
            .open(path)
            .is_err_and(|error| error.kind() == ErrorKind::PermissionDenied)
    })
}
