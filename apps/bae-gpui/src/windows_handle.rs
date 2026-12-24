//! The Windows handle of a GPUI window.
use std::io;

use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;

/// The handle, which lives as long as `window` does.
pub(crate) fn hwnd(window: &Window) -> io::Result<HWND> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| io::Error::other(error.to_string()))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get() as HWND),
        _ => Err(io::Error::other("The window has no Windows handle")),
    }
}
