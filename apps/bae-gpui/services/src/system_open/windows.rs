use std::ffi::OsString;

use gpui::{App, Task, Window};
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::UI::{
        Shell::{ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

use crate::window_owner::window_owner;

/// Opens `target`, or answers why Windows refused it.
pub(crate) fn system_open(
    target: OsString,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), String>> {
    let owner = match window_owner(window) {
        Ok(owner) => owner,
        Err(error) => return Task::ready(Err(error.to_string())),
    };
    // ShellExecuteExW can run a nested message loop, so it runs in a task of
    // GPUI's thread, with no App borrow across it.
    cx.spawn(async move |_| {
        let target = HSTRING::from(target.as_os_str());
        let mut launch = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            // The caller shows a failure in its own window.
            fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            hwnd: owner,
            lpVerb: w!("open"),
            lpFile: PCWSTR(target.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // SAFETY: The structure states its own size, and its strings live through
        // the call. GPUI's thread has COM initialized.
        unsafe { ShellExecuteExW(&mut launch) }.map_err(|error| error.to_string())
    })
}
