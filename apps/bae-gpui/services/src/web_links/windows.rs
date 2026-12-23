use gpui::{App, Task, Window};
use url::Url;
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::UI::{
        Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

use super::WebLinkError;
use crate::window_owner::window_owner;

pub(super) fn open(url: Url, window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    let failed = |error: &dyn std::fmt::Display| {
        tracing::warn!("Windows could not open a web page: {error}");
        WebLinkError::Failed
    };
    let owner = match window_owner(window) {
        Ok(owner) => owner,
        Err(error) => return Task::ready(Err(failed(&error))),
    };
    // ShellExecuteExW can run a nested message loop, so it runs in a task of
    // GPUI's thread, with no App borrow across it.
    cx.spawn(async move |_| {
        let address = HSTRING::from(url.as_str());
        let mut launch = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC,
            hwnd: owner,
            lpVerb: w!("open"),
            lpFile: PCWSTR(address.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // SAFETY: The structure states its own size, and its strings live through
        // the call. GPUI's thread has COM initialized.
        unsafe { ShellExecuteExW(&mut launch) }.map_err(|error| failed(&error))
    })
}
