use std::io;

use gpui::Window;
use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindowAsync, SW_RESTORE};

use super::WindowPlacementError;
use crate::windows_handle;

pub(super) fn restore(window: &Window) -> Result<(), WindowPlacementError> {
    let restore = || {
        let hwnd = windows_handle::hwnd(window)?;
        // The borrowed window keeps its HWND alive for this call.
        if unsafe { ShowWindowAsync(hwnd, SW_RESTORE) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    };
    restore().map_err(WindowPlacementError::Desktop)
}
