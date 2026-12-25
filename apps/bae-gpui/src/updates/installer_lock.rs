//! The lock that Velopack's installer takes on the package folder that it installs from.

use std::{
    fs::{File, OpenOptions},
    io,
    path::Path,
};

/// Take the installer's lock of the package folder `folder`. Dropping the returned file releases
/// the lock. `None` means that an installer has it.
///
/// Velopack's `try_get_exclusive_lock` sleeps for 2 s in total before it gives up, and its error
/// does not tell a taken lock from a disk failure, so bae takes the lock itself.
pub(super) fn lock_package(folder: &Path) -> io::Result<Option<File>> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    lock_file(options, &folder.join(".velopack_lock"))
}

#[cfg(target_os = "linux")]
#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
fn lock_file(options: OpenOptions, path: &Path) -> io::Result<Option<File>> {
    use std::{mem, os::fd::AsRawFd};

    let file = options.open(path)?;
    // A zeroed flock starts at the file's first byte, covers the whole file and has the zero
    // process id that an open file description lock takes.
    let mut lock: libc::flock = unsafe { mem::zeroed() };
    lock.l_type = libc::F_WRLCK as libc::c_short;
    lock.l_whence = libc::SEEK_SET as libc::c_short;
    // The updater locks with `lockf`, which an open file description lock conflicts with and
    // `flock` does not see. fcntl borrows the initialized lock until it returns.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &lock) } == 0 {
        return Ok(Some(file));
    }
    let error = io::Error::last_os_error();
    match error.raw_os_error() {
        Some(libc::EAGAIN | libc::EACCES) => Ok(None),
        _ => Err(error),
    }
}

/// The updater opens the file and shares nothing. bae shares deletion, so that it can delete the
/// folder while it has the file open.
#[cfg(windows)]
#[expect(clippy::disallowed_methods, reason = "update packages are outside the music library")]
fn lock_file(mut options: OpenOptions, path: &Path) -> io::Result<Option<File>> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::{
        Foundation::ERROR_SHARING_VIOLATION, Storage::FileSystem::FILE_SHARE_DELETE,
    };

    match options.share_mode(FILE_SHARE_DELETE).open(path) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32) => Ok(None),
        Err(error) => Err(error),
    }
}
