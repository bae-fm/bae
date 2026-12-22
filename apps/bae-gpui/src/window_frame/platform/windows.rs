use std::io;

use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{IsIconic, ShowWindowAsync, SW_RESTORE},
};

use super::WindowPlacementError;

fn handle(window: &Window) -> io::Result<HWND> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| io::Error::other(error.to_string()))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get() as HWND),
        _ => Err(io::Error::other("The window has no Windows handle")),
    }
}

pub(super) fn is_minimized(window: &Window) -> Result<bool, WindowPlacementError> {
    let hwnd = handle(window).map_err(WindowPlacementError::Desktop)?;
    // The borrowed window keeps its HWND alive for this call.
    Ok(unsafe { IsIconic(hwnd) != 0 })
}

pub(super) fn restore(window: &Window) -> Result<(), WindowPlacementError> {
    let restore = || {
        let hwnd = handle(window)?;
        // The borrowed window keeps its HWND alive for this call.
        if unsafe { ShowWindowAsync(hwnd, SW_RESTORE) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    };
    restore().map_err(WindowPlacementError::Desktop)
}
