use std::io;

use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::RemoteDesktop::{
        WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
    },
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{WM_NCDESTROY, WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK},
    },
};

/// This module's subclass of the window, apart from any other subclass of it.
const SUBCLASS: usize = 1;

/// Sends once for each unlock of the session that Windows reports to `window`, until the window
/// is destroyed.
pub(super) fn watch(window: &Window, unlocked: async_channel::Sender<()>) -> io::Result<()> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| io::Error::other(error.to_string()))?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return Err(io::Error::other("The window has no Windows handle"));
    };
    let hwnd = handle.hwnd.get() as HWND;
    let unlocked = Box::into_raw(Box::new(unlocked));
    // SAFETY: the borrowed GPUI window keeps `hwnd` alive, this thread made it, and the
    // procedure frees `unlocked` as the window is destroyed.
    if unsafe { SetWindowSubclass(hwnd, Some(session_messages), SUBCLASS, unlocked as usize) } == 0
    {
        // SAFETY: Windows kept no pointer to the sender.
        drop(unsafe { Box::from_raw(unlocked) });
        return Err(io::Error::other("Windows did not watch the window's messages"));
    }
    // SAFETY: `hwnd` is alive, as above.
    if unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// SAFETY: Windows calls this on the window's thread with the `data` that [`watch`] gave it.
unsafe extern "system" fn session_messages(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    let unlocked = data as *mut async_channel::Sender<()>;
    match message {
        WM_WTSSESSION_CHANGE if wparam == WTS_SESSION_UNLOCK as usize => {
            // SAFETY: the sender lives until the window is destroyed.
            if let Err(error) = unsafe { &*unlocked }.try_send(()) {
                tracing::debug!(%error, "Nothing listens for the session's unlock");
            }
        }
        WM_NCDESTROY => {
            // SAFETY: the window's last message, after which nothing reads the sender.
            unsafe {
                WTSUnRegisterSessionNotification(hwnd);
                RemoveWindowSubclass(hwnd, Some(session_messages), SUBCLASS);
                drop(Box::from_raw(unlocked));
            }
        }
        _ => {}
    }
    // SAFETY: passes the message that Windows gave this procedure on.
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}
