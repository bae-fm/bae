use std::sync::mpsc;

use nokhwa::utils::CameraInfo;

use super::CameraFailure;

/// Ask macOS for the camera, which shows its prompt the first time, and wait
/// for the answer.
pub(super) fn request_access() -> Result<(), CameraFailure> {
    if nokhwa::nokhwa_check() {
        return Ok(());
    }
    let (answer, answered) = mpsc::sync_channel(1);
    nokhwa::nokhwa_initialize(move |granted| {
        if answer.try_send(granted).is_err() {
            tracing::warn!("macOS answered the camera request more than once");
        }
    });
    match answered.recv() {
        Ok(true) => Ok(()),
        Ok(false) => Err(CameraFailure::AccessOff),
        Err(error) => {
            tracing::warn!(%error, "macOS dropped the camera request with no answer");
            Err(CameraFailure::Unavailable)
        }
    }
}

/// [`request_access`] has answered for access.
pub(super) fn access_off(_: &[CameraInfo]) -> bool {
    false
}
