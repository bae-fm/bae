use std::{
    ffi::OsString,
    io,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::null_mut,
};

use windows_sys::Win32::{
    Foundation::ERROR_ALREADY_EXISTS,
    Storage::FileSystem::{
        CreateDirectoryW, CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING, READ_CONTROL,
    },
    UI::Shell::GetUserProfileDirectoryW,
};

use super::{permission, OpenError};
use crate::{
    windows_handle::{file_information, owned},
    windows_security::{current_token, verify_private, wide, PrivateAccess},
};

/// The home directory of the user whose token the process has.
pub(crate) fn account_home() -> io::Result<PathBuf> {
    let token = current_token()?;
    let mut path = vec![0; 32_768];
    let mut length = path.len() as u32;
    // The token and output buffer remain valid for the synchronous call.
    if unsafe { GetUserProfileDirectoryW(token.as_raw_handle(), path.as_mut_ptr(), &mut length) }
        == 0
    {
        return Err(io::Error::last_os_error());
    }
    let length =
        path.iter().position(|unit| *unit == 0).filter(|length| *length != 0).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid Windows profile path")
        })?;
    Ok(PathBuf::from(OsString::from_wide(&path[..length])))
}

/// Open the directory at `path`, which the call makes when it is missing, and refuse one that
/// the user of `sid` does not have alone. With `inherit`, what is made in the directory is the
/// user's alone too.
pub(crate) fn open(path: &Path, sid: &str, inherit: bool) -> Result<OwnedHandle, OpenError> {
    let path_name = create(path, sid, inherit).map_err(OpenError::Create)?;
    checked(&path_name, sid).map_err(OpenError::Refused)
}

/// Make the directory at `path` where it is missing, and answer its name for the system.
fn create(path: &Path, sid: &str, inherit: bool) -> io::Result<Vec<u16>> {
    let path_name = wide(path.as_os_str())?;
    let access = PrivateAccess::directory(sid, inherit)?;
    // Both inputs are live and the security attributes make the directory private.
    if unsafe { CreateDirectoryW(path_name.as_ptr(), &access.attributes()) } == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_ALREADY_EXISTS as i32) {
            return Err(error);
        }
    }
    Ok(path_name)
}

/// The directory named `path_name`, opened, where the user of `sid` has it alone.
fn checked(path_name: &[u16], sid: &str) -> io::Result<OwnedHandle> {
    // Opening the directory without delete sharing pins it while we use it.
    let directory = owned(unsafe {
        CreateFileW(
            path_name.as_ptr(),
            READ_CONTROL,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    })?;
    let info = file_information(&directory)?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0
        || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
    {
        return Err(permission("the private directory must be a real directory"));
    }
    verify_private(&directory, sid)?;
    Ok(directory)
}
