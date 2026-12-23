use std::path::PathBuf;

use gpui::{App, Task, Window};
use windows::{
    core::HSTRING,
    Win32::UI::Shell::{ILFree, SHOpenFolderAndSelectItems, SHParseDisplayName},
};

use super::FileManagerError;
use crate::system_open::system_open;

pub(super) fn show(
    folder: PathBuf,
    _window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    // The shell can run a nested message loop, so it runs in a task of GPUI's thread, with no
    // App borrow across it.
    cx.spawn(async move |_| {
        let failed = |error: &dyn std::fmt::Display| {
            tracing::warn!("Windows could not show a folder in Explorer: {error}");
            FileManagerError::Failed
        };
        let path = HSTRING::from(folder.as_os_str());
        let mut item = std::ptr::null_mut();
        // SAFETY: the path lives through the call, which writes `item` when it succeeds. GPUI's
        // thread has COM initialized.
        unsafe { SHParseDisplayName(&path, None, &mut item, 0, None) }
            .map_err(|error| failed(&error))?;
        // With no items named, Explorer opens the folder that contains `item` and selects it.
        // SAFETY: `item` is the list `SHParseDisplayName` just made.
        let shown = unsafe { SHOpenFolderAndSelectItems(item, None, 0) };
        // SAFETY: the shell allocated `item`, which nothing uses after this.
        unsafe { ILFree(Some(item)) };
        shown.map_err(|error| failed(&error))
    })
}

pub(super) fn open(
    folder: PathBuf,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    let opened = system_open(folder.into_os_string(), window, cx);
    cx.spawn(async move |_| {
        opened.await.map_err(|error| {
            tracing::warn!("Windows could not open a folder: {error}");
            FileManagerError::Failed
        })
    })
}
