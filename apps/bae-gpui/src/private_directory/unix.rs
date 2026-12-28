use std::{
    ffi::{CStr, OsStr},
    fs::{DirBuilder, File, OpenOptions},
    io,
    mem::MaybeUninit,
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    ptr,
};

use super::OpenError;

#[expect(clippy::disallowed_methods, reason = "these directories are outside the library")]
pub fn open(path: &Path) -> Result<(File, libc::uid_t), OpenError> {
    match DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(OpenError::Create(error)),
    }
    checked(path).map_err(OpenError::Refused)
}

/// The directory at `path`, opened, where it is this user's alone.
#[expect(clippy::disallowed_methods, reason = "these directories are outside the library")]
fn checked(path: &Path) -> io::Result<(File, libc::uid_t)> {
    let directory = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(path)?;
    let owner = effective_uid();
    let metadata = directory.metadata()?;
    if metadata.uid() != owner || metadata.mode() & 0o777 != 0o700 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("The directory {} must be private and belong to this user", path.display()),
        ));
    }
    Ok((directory, owner))
}

pub(crate) fn effective_uid() -> libc::uid_t {
    // geteuid has no pointer arguments and cannot fail.
    unsafe { libc::geteuid() }
}

/// The home directory that the system's record of this user's account names.
pub(crate) fn account_home() -> io::Result<PathBuf> {
    let uid = effective_uid();
    let mut bytes = vec![0; 4096];
    loop {
        let mut record = MaybeUninit::<libc::passwd>::uninit();
        let mut result = ptr::null_mut();
        // getpwuid_r borrows the record and buffer and points result into them on success.
        let status = unsafe {
            libc::getpwuid_r(uid, record.as_mut_ptr(), bytes.as_mut_ptr(), bytes.len(), &mut result)
        };
        match status {
            0 if result.is_null() => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "the user has no account record",
                ))
            }
            0 => {
                // pw_dir is a NUL-terminated string in the live lookup buffer.
                let home = unsafe { CStr::from_ptr((*result).pw_dir) };
                let home = PathBuf::from(OsStr::from_bytes(home.to_bytes()));
                if !home.is_absolute() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the account has no absolute home directory",
                    ));
                }
                return Ok(home);
            }
            libc::ERANGE if bytes.len() < 1 << 20 => bytes.resize(bytes.len() * 2, 0),
            status => return Err(io::Error::from_raw_os_error(status)),
        }
    }
}
