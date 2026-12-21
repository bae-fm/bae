use std::io;

use windows_sys::Win32::{
    Foundation::{
        GetLastError, ERROR_ACCESS_DENIED, ERROR_INVALID_HANDLE, ERROR_INVALID_PARAMETER,
    },
    System::Console::{AttachConsole, ATTACH_PARENT_PROCESS},
};

pub(crate) fn attach_to_parent() -> io::Result<()> {
    // Windows preserves standard handles supplied with STARTF_USESTDHANDLES.
    // Attach before Rust checks whether stdout is a terminal.
    // SAFETY: AttachConsole takes the documented parent-process sentinel.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0 {
        return Ok(());
    }
    // SAFETY: Read the thread's last error directly after the failed call.
    match unsafe { GetLastError() } {
        ERROR_ACCESS_DENIED | ERROR_INVALID_HANDLE | ERROR_INVALID_PARAMETER => Ok(()),
        error => Err(io::Error::from_raw_os_error(error as i32)),
    }
}
