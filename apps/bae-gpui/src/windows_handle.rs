//! The Windows handle of a GPUI window.
use std::io;

use bae_gpui_services::window_owner::window_owner;
use gpui::Window;
use windows_sys::Win32::Foundation::HWND;

/// The handle, which lives as long as `window` does.
pub(crate) fn hwnd(window: &Window) -> io::Result<HWND> {
    window_owner(window).map(|owner| owner.0).map_err(|error| io::Error::other(error.to_string()))
}
