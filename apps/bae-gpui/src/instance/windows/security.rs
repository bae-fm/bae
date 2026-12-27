use std::io;
use std::os::windows::io::{AsRawHandle, OwnedHandle};

use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

use super::permission;
use crate::{windows_handle::owned, windows_security::process_sid};

pub(super) fn authenticate(pid: u32, expected: &str) -> io::Result<OwnedHandle> {
    if pid == 0 || pid == u32::MAX {
        return Err(permission("the local launch peer has an invalid process ID"));
    }
    // A query handle lets us read the process token without modifying the process.
    let process = owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })?;
    if process_sid(process.as_raw_handle())? != expected {
        return Err(permission("the local launch peer belongs to another user"));
    }
    Ok(process)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_security::current_sid;

    #[test]
    fn windows_pipe_peer_check_refuses_a_different_sid() {
        let local = current_sid().unwrap();
        let pid = std::process::id();
        authenticate(pid, &local).unwrap();
        let error = authenticate(pid, "S-1-5-7").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    }
}
