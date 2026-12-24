use nokhwa::utils::CameraInfo;
use windows::{
    core::HSTRING,
    Devices::Enumeration::{DeviceAccessInformation, DeviceAccessStatus, DeviceClass},
    Win32::System::LibraryLoader::{LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
};

use super::CameraFailure;

/// Load Media Foundation, which nokhwa calls and Windows' N editions lack until
/// the person installs the Media Feature Pack. The app's link delay-loads these
/// libraries (bazel/member_rustc.bzl), and a call into one that does not load
/// ends the process.
pub(super) fn load_media_foundation() -> Result<(), CameraFailure> {
    load_libraries(|library| {
        // SAFETY: these are Windows' own libraries, read from the system folder.
        unsafe { LoadLibraryExW(&HSTRING::from(library), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
            .map(|_| ())
    })
}

fn load_libraries(load: impl Fn(&str) -> windows::core::Result<()>) -> Result<(), CameraFailure> {
    for library in ["mf.dll", "mfplat.dll", "mfreadwrite.dll"] {
        load(library).map_err(|error| {
            tracing::warn!(%error, library, "could not load Media Foundation");
            CameraFailure::NoMediaFoundation
        })?;
    }
    Ok(())
}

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

#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::ERROR_MOD_NOT_FOUND;

    use super::*;

    #[test]
    fn a_library_that_does_not_load_is_no_media_foundation() {
        let loaded = load_libraries(|library| match library {
            "mfplat.dll" => Err(ERROR_MOD_NOT_FOUND.into()),
            _ => Ok(()),
        });
        assert_eq!(loaded, Err(CameraFailure::NoMediaFoundation));
        assert_eq!(load_libraries(|_| Ok(())), Ok(()));
    }
}
