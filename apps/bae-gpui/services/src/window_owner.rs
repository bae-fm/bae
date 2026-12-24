//! The Win32 handle of a GPUI window, which also owns its system dialogs and sheets, and the COM
//! apartment a dialog runs in.

use std::fmt;

use gpui::Window;
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::HWND,
    System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
};

/// Why a window gave no Win32 handle.
#[derive(Debug)]
pub enum WindowOwnerError {
    Unavailable(HandleError),
    NotWin32,
}

impl fmt::Display for WindowOwnerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(error) => write!(f, "The window has no handle: {error}"),
            Self::NotWin32 => f.write_str("The window has no Win32 handle"),
        }
    }
}

/// The handle, which lives as long as `window` does.
pub fn window_owner(window: &Window) -> Result<HWND, WindowOwnerError> {
    let handle = HasWindowHandle::window_handle(window).map_err(WindowOwnerError::Unavailable)?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as *mut _)),
        _ => Err(WindowOwnerError::NotWin32),
    }
}

/// A single-threaded COM apartment, entered until dropped.
pub(crate) struct Apartment;

impl Apartment {
    pub(crate) fn enter() -> windows::core::Result<Self> {
        // SAFETY: Each successful initialization is balanced by Drop.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: This value never leaves the thread that initialized COM.
        unsafe { CoUninitialize() };
    }
}
