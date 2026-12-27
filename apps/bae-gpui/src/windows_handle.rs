//! Windows handles: a GPUI window's, and one that Win32 opens for bae to close.
use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
};

use bae_gpui_services::window_owner::window_owner;
use gpui::Window;
use windows_sys::Win32::{
    Foundation::{HANDLE, HWND, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION},
};

/// Takes a handle returned by Win32 after checking both common failure values.
pub(crate) fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // The caller passes a newly acquired handle and gives up its ownership.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// The attributes and the count of names of the file that the handle has open.
pub(crate) fn file_information(file: &OwnedHandle) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // Win32 fills the record while the file handle remains live.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

/// The handle, which lives as long as `window` does.
pub(crate) fn hwnd(window: &Window) -> io::Result<HWND> {
    window_owner(window).map(|owner| owner.0).map_err(|error| io::Error::other(error.to_string()))
}
