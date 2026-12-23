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

pub(super) fn open(url: Url, window: &mut Window, _: &mut App) -> Task<Result<(), WebLinkError>> {
    let Some(owner) = window_owner(window) else {
        return Task::ready(Err(WebLinkError::Failed));
    };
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
    let opened = unsafe { ShellExecuteExW(&mut launch) };
    Task::ready(opened.map_err(|error| {
        tracing::warn!("Windows could not open a web page: {error}");
        WebLinkError::Failed
    }))
}
