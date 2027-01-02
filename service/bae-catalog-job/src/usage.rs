//! What an update uses of its container: its memory and its disk.

use std::path::Path;

/// The most memory the process has used, in bytes.
pub fn most_memory() -> std::io::Result<u64> {
    // SAFETY: an all-zero rusage is a valid value, which getrusage fills in.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: getrusage writes into the struct we pass.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // Linux states it in KiB.
    Ok(usage.ru_maxrss as u64 * 1024)
}

/// The bytes in use on the disk that has `path`.
pub(crate) fn disk(path: &Path) -> std::io::Result<u64> {
    use std::os::unix::ffi::OsStrExt as _;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: an all-zero statvfs is a valid value, which statvfs fills in.
    let mut disk: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: the path ends with a zero byte, and statvfs writes into the
    // struct we pass.
    if unsafe { libc::statvfs(path.as_ptr(), &mut disk) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok((disk.f_blocks as u64 - disk.f_bfree as u64) * disk.f_frsize as u64)
}
