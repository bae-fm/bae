//! The Win32 window that owns a system dialog or sheet.

use std::fmt;

use gpui::Window;
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;

/// Why a window gave no Win32 handle.
#[derive(Debug)]
pub(crate) enum WindowOwnerError {
    Unavailable(HandleError),
    NotWin32,
}

impl fmt::Display for WindowOwnerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(error) => write!(f, "The owner window has no handle: {error}"),
            Self::NotWin32 => f.write_str("The owner has no Win32 window"),
        }
    }
}

pub(crate) fn window_owner(window: &Window) -> Result<HWND, WindowOwnerError> {
    let handle = HasWindowHandle::window_handle(window).map_err(WindowOwnerError::Unavailable)?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as *mut _)),
        _ => Err(WindowOwnerError::NotWin32),
    }
}
